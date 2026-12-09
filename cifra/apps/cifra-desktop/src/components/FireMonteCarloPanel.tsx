import { useEffect, useState } from "react";
import type { DemoBundle, FireMonteCarloDto, FireMonteCarloRequest } from "../bindings.specta";
import { loadFireConfig, runFireMonteCarlo, saveFireConfig } from "../lib/backend";
import { formatPercentText, parseLocalizedNumber } from "../lib/format";
import { it, tr } from "../lib/i18n";
import { Card, Stat } from "./Card";
import { Icon } from "./Icons";
import { Money } from "./Money";

function majorText(minor: number): string {
  return (minor / 100).toFixed(2).replace(".", ",");
}

/**
 * Parametri di partenza: patrimonio e spese vengono sempre dal vault, il
 * versamento annuo è il risparmio mensile reale portato a dodici mesi. I
 * rendimenti sono assunzioni modificabili, non dati storici: il seed 42 rende
 * ripetibile la prima simulazione.
 */
function defaults(bundle: DemoBundle): FireMonteCarloRequest {
  return {
    current_age: 40,
    independence_age: 60,
    final_age: 90,
    initial: majorText(Math.max(0, bundle.wealth.net_worth.net.minor)),
    annual_contribution: majorText(Math.max(0, bundle.planning.monthly_savings.minor) * 12),
    annual_expenses: majorText(Math.max(0, bundle.planning.annual_expenses.minor)),
    pension_monthly: "0",
    pension_age: 67,
    buffer_years: 1,
    equity_share_percent: "70",
    cost_basis_percent: "80",
    capital_gain_tax_percent: "26",
    annual_wealth_tax_percent: "0,2",
    withdrawal_fee_percent: "0,2",
    pension_tax_percent: "0",
    inflation_percent: "2",
    expected_equity_return_percent: "7",
    equity_volatility_percent: "15",
    expected_bond_return_percent: "3",
    bond_volatility_percent: "5",
    withdrawal_rate_percent: "4",
    scenarios: 5000,
    seed: 42,
  };
}

/** La configurazione salvata fornisce le scelte, il vault fornisce i saldi. */
function withVaultData(
  config: FireMonteCarloRequest,
  bundle: DemoBundle,
): FireMonteCarloRequest {
  const current = defaults(bundle);
  return {
    ...config,
    initial: current.initial,
    annual_expenses: current.annual_expenses,
  };
}

function dataIssue(bundle: DemoBundle): string | null {
  if (bundle.wealth.net_worth.net.minor <= 0) {
    return tr(
      "Patrimonio netto non disponibile nell'archivio: la simulazione non parte e nessun valore viene inventato.",
    );
  }
  if (bundle.planning.annual_expenses.minor <= 0) {
    return tr(
      "Spese annuali non disponibili nell'archivio: la simulazione non parte e nessun valore viene inventato.",
    );
  }
  return null;
}

/**
 * Controllo di forma prima di chiamare il motore: nessun calcolo finanziario,
 * solo messaggi espliciti per i parametri che impedirebbero la simulazione.
 */
function validateRequest(request: FireMonteCarloRequest): string | null {
  if (
    !(
      request.current_age < request.independence_age &&
      request.independence_age < request.final_age &&
      request.final_age <= 110
    )
  ) {
    return tr(
      "Le età non sono valide: servono età oggi < indipendenza < finale, con finale al massimo 110.",
    );
  }
  if (request.scenarios < 2 || request.scenarios > 50_000) {
    return tr("Le simulazioni devono essere comprese fra 2 e 50.000.");
  }
  if (request.buffer_years > 10) {
    return tr("Il buffer non può superare 10 anni di spesa.");
  }
  const initial = parseLocalizedNumber(request.initial);
  if (initial === null || initial <= 0) {
    return tr("Il patrimonio iniziale deve essere un numero positivo.");
  }
  const contribution = parseLocalizedNumber(request.annual_contribution);
  if (contribution === null || contribution < 0) {
    return tr("Il versamento annuo deve essere un numero non negativo.");
  }
  const expenses = parseLocalizedNumber(request.annual_expenses);
  if (expenses === null || expenses <= 0) {
    return tr("Le spese annuali devono essere un numero positivo.");
  }
  const pension = parseLocalizedNumber(request.pension_monthly);
  if (pension === null || pension < 0) {
    return tr("La pensione mensile deve essere un numero non negativo.");
  }
  for (const text of [
    request.equity_share_percent,
    request.cost_basis_percent,
    request.capital_gain_tax_percent,
    request.annual_wealth_tax_percent,
    request.withdrawal_fee_percent,
    request.pension_tax_percent,
  ]) {
    const value = parseLocalizedNumber(text);
    if (value === null || value < 0 || value > 100) {
      return tr("Le percentuali di quote, costi e imposte devono essere comprese fra 0% e 100%.");
    }
  }
  for (const text of [
    request.expected_equity_return_percent,
    request.expected_bond_return_percent,
  ]) {
    const value = parseLocalizedNumber(text);
    if (value === null || value <= -100 || value > 100) {
      return tr("I rendimenti attesi devono essere maggiori di -100% e al massimo 100%.");
    }
  }
  for (const text of [request.equity_volatility_percent, request.bond_volatility_percent]) {
    const value = parseLocalizedNumber(text);
    if (value === null || value < 0 || value > 200) {
      return tr("Le volatilità devono essere comprese fra 0% e 200%.");
    }
  }
  const inflation = parseLocalizedNumber(request.inflation_percent);
  if (inflation === null || inflation <= -100) {
    return tr("L'inflazione deve essere maggiore di -100%.");
  }
  const withdrawal = parseLocalizedNumber(request.withdrawal_rate_percent);
  if (withdrawal === null || withdrawal <= 0 || withdrawal > 100) {
    return tr("Il tasso di prelievo deve essere maggiore di 0% e al massimo 100%.");
  }
  return null;
}

function TextInput({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <label>
      <span className="label">{label}</span>
      <input
        className="field mt-1 h-8 text-right"
        inputMode="decimal"
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
    </label>
  );
}

function NumberInput({
  label,
  value,
  onChange,
}: {
  label: string;
  value: number;
  onChange: (value: number) => void;
}) {
  return (
    <label>
      <span className="label">{label}</span>
      <input
        className="field mt-1 h-8 text-right"
        inputMode="numeric"
        value={value}
        onChange={(event) => onChange(Number(event.target.value) || 0)}
      />
    </label>
  );
}

function PercentileBlock({
  title,
  p10,
  p50,
  p90,
  privacy,
}: {
  title: string;
  p10: FireMonteCarloDto["p10_final"];
  p50: FireMonteCarloDto["p50_final"];
  p90: FireMonteCarloDto["p90_final"];
  privacy: boolean;
}) {
  return (
    <div className="rounded-lg border border-hairline p-3">
      <div className="label mb-2">{title}</div>
      <div className="grid grid-cols-3 gap-2 text-[12px]">
        <div>
          <div className="text-muted">{tr("10° percentile")}</div>
          <Money value={p10} privacy={privacy} />
        </div>
        <div>
          <div className="text-muted">{tr("Mediana")}</div>
          <Money value={p50} privacy={privacy} />
        </div>
        <div>
          <div className="text-muted">{tr("90° percentile")}</div>
          <Money value={p90} privacy={privacy} />
        </div>
      </div>
    </div>
  );
}

export function FireMonteCarloPanel({
  bundle,
  privacy,
  initialResult,
}: {
  bundle: DemoBundle;
  privacy: boolean;
  initialResult?: FireMonteCarloDto;
}) {
  const unavailableReason = dataIssue(bundle);
  const [form, setForm] = useState<FireMonteCarloRequest>(() => defaults(bundle));
  const [result, setResult] = useState<FireMonteCarloDto | null>(initialResult ?? null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [savedNotice, setSavedNotice] = useState(false);

  function update<K extends keyof FireMonteCarloRequest>(
    key: K,
    value: FireMonteCarloRequest[K],
  ) {
    setForm((current) => ({ ...current, [key]: value }));
  }

  async function execute(request: FireMonteCarloRequest, persist: boolean) {
    if (unavailableReason) {
      setError(unavailableReason);
      return;
    }
    const issue = validateRequest(request);
    if (issue) {
      setResult(null);
      setSavedNotice(false);
      setError(issue);
      return;
    }
    setBusy(true);
    setError(null);
    setSavedNotice(false);
    try {
      const next = await runFireMonteCarlo(request);
      // Il seed effettivo viene fissato nella forma: con seed 0 la prima
      // esecuzione estrae uno scenario e le successive lo ripetono.
      const effective = { ...request, seed: next.seed };
      setResult(next);
      setForm(effective);
      if (persist) {
        try {
          await saveFireConfig(effective);
          setSavedNotice(true);
        } catch (cause) {
          setError(
            tr(
              "Risultato calcolato, ma la configurazione FIRE non è stata salvata: {reason}",
              {
                reason:
                  cause instanceof Error ? cause.message : tr("errore di archiviazione"),
              },
            ),
          );
        }
      }
    } catch (cause) {
      setResult(null);
      setError(cause instanceof Error ? cause.message : tr("Simulazione FIRE non riuscita."));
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
        const saved = await loadFireConfig();
        if (saved) next = withVaultData(saved, bundle);
      } catch {
        // Nessuna configurazione salvata: si parte dai default del vault.
      }
      if (cancelled) return;
      setForm(next);
      await execute(next, false);
    }
    void boot();
    return () => {
      cancelled = true;
    };
    // La simulazione parte una volta con i dati dell'archivio.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    setForm((current) => ({
      ...current,
      initial: majorText(Math.max(0, bundle.wealth.net_worth.net.minor)),
      annual_expenses: majorText(Math.max(0, bundle.planning.annual_expenses.minor)),
    }));
  }, [bundle.wealth.net_worth.net.minor, bundle.planning.annual_expenses.minor]);

  const pathRows = result?.paths.filter(
    (point, index) =>
      index === 0 ||
      index === result.paths.length - 1 ||
      point.age % 5 === 0 ||
      point.age === result.independence_age,
  );

  return (
    <div data-testid="fire-monte-carlo" className="col-span-12">
      <Card
        className="col-span-12"
        title={tr("Monte Carlo FIRE")}
        hint={tr(
          "Rendimenti annuali normali indipendenti per azioni e obbligazioni, con i parametri scelti qui. Il seme rende il risultato ripetibile.",
        )}
      >
        {unavailableReason ? (
          <p role="alert" className="flex items-start gap-1.5 text-[12px] text-neg">
            <Icon name="alert" size={13} />
            {unavailableReason}
          </p>
        ) : (
          <p className="mb-4 text-[11px] leading-relaxed text-muted">
            {tr(
              "Patrimonio netto del vault: {net} · spese annue: {expenses} · versamento annuo predefinito: {savings}.",
              {
                net: privacy ? "•••••" : bundle.wealth.net_worth.net.text,
                expenses: privacy ? "•••••" : bundle.planning.annual_expenses.text,
                savings: privacy
                  ? "•••••"
                  : majorText(Math.max(0, bundle.planning.monthly_savings.minor) * 12),
              },
            )}
          </p>
        )}

        <div className="grid grid-cols-2 gap-3 md:grid-cols-4 xl:grid-cols-6">
          <NumberInput
            label={tr("Età oggi")}
            value={form.current_age}
            onChange={(value) => update("current_age", value)}
          />
          <NumberInput
            label={tr("Età indipendenza")}
            value={form.independence_age}
            onChange={(value) => update("independence_age", value)}
          />
          <NumberInput
            label={tr("Età finale")}
            value={form.final_age}
            onChange={(value) => update("final_age", value)}
          />
          <TextInput
            label={tr("Versamento annuo")}
            value={form.annual_contribution}
            onChange={(value) => update("annual_contribution", value)}
          />
          <TextInput
            label={tr("Quota azionaria %")}
            value={form.equity_share_percent}
            onChange={(value) => update("equity_share_percent", value)}
          />
          <NumberInput
            label={tr("Simulazioni")}
            value={form.scenarios}
            onChange={(value) => update("scenarios", value)}
          />
          <TextInput
            label={tr("Rendimento atteso azioni %")}
            value={form.expected_equity_return_percent}
            onChange={(value) => update("expected_equity_return_percent", value)}
          />
          <TextInput
            label={tr("Volatilità azioni %")}
            value={form.equity_volatility_percent}
            onChange={(value) => update("equity_volatility_percent", value)}
          />
          <TextInput
            label={tr("Rendimento atteso bond %")}
            value={form.expected_bond_return_percent}
            onChange={(value) => update("expected_bond_return_percent", value)}
          />
          <TextInput
            label={tr("Volatilità bond %")}
            value={form.bond_volatility_percent}
            onChange={(value) => update("bond_volatility_percent", value)}
          />
          <TextInput
            label={tr("Inflazione %")}
            value={form.inflation_percent}
            onChange={(value) => update("inflation_percent", value)}
          />
          <TextInput
            label={tr("Tasso di prelievo %")}
            value={form.withdrawal_rate_percent}
            onChange={(value) => update("withdrawal_rate_percent", value)}
          />
        </div>

        <details className="mt-3 rounded-lg border border-hairline px-3 py-2">
          <summary className="cursor-pointer text-[12px] text-ink-2">
            {tr("Assunzioni avanzate")}
          </summary>
          <div className="mt-3 grid grid-cols-2 gap-3 md:grid-cols-4 xl:grid-cols-4">
            <TextInput
              label={tr("Pensione mensile")}
              value={form.pension_monthly}
              onChange={(value) => update("pension_monthly", value)}
            />
            <NumberInput
              label={tr("Età pensione")}
              value={form.pension_age}
              onChange={(value) => update("pension_age", value)}
            />
            <NumberInput
              label={tr("Buffer (anni di spesa)")}
              value={form.buffer_years}
              onChange={(value) => update("buffer_years", value)}
            />
            <NumberInput
              label={tr("Seme (0 = nuovo)")}
              value={form.seed}
              onChange={(value) => update("seed", value)}
            />
            <TextInput
              label={tr("Costo di carico %")}
              value={form.cost_basis_percent}
              onChange={(value) => update("cost_basis_percent", value)}
            />
            <TextInput
              label={tr("Imposta plusvalenze %")}
              value={form.capital_gain_tax_percent}
              onChange={(value) => update("capital_gain_tax_percent", value)}
            />
            <TextInput
              label={tr("Tassa patrimoniale %")}
              value={form.annual_wealth_tax_percent}
              onChange={(value) => update("annual_wealth_tax_percent", value)}
            />
            <TextInput
              label={tr("Commissione di prelievo %")}
              value={form.withdrawal_fee_percent}
              onChange={(value) => update("withdrawal_fee_percent", value)}
            />
            <TextInput
              label={tr("Tassazione pensione %")}
              value={form.pension_tax_percent}
              onChange={(value) => update("pension_tax_percent", value)}
            />
          </div>
        </details>

        <div className="mt-4 flex flex-wrap items-center gap-3">
          <button
            type="button"
            className="btn h-8 text-[12px]"
            disabled={busy || unavailableReason !== null}
            onClick={() => void execute(form, true)}
          >
            {busy ? tr("Calcolo…") : tr("Simula FIRE")}
          </button>
          {savedNotice && (
            <span role="status" className="text-[11px] text-pos">
              {tr("Configurazione FIRE salvata nell'archivio.")}
            </span>
          )}
        </div>

        {error && (
          <p role="alert" className="mt-3 flex items-start gap-1.5 text-[12px] text-neg">
            <Icon name="alert" size={13} />
            {error}
          </p>
        )}

        {busy && !result && (
          <p className="mt-4 text-[12px] text-muted">
            {tr("Calcolo di {n} percorsi…", { n: form.scenarios })}
          </p>
        )}

        {!result && !error && !busy && (
          <p className="mt-4 text-[12px] text-muted">
            {tr(
              "Nessun risultato: premi Simula FIRE per calcolare la probabilità e i percentili.",
            )}
          </p>
        )}

        {result && (
          <div className="mt-5 border-t border-line pt-4">
            <p className="mb-3 text-[11px] text-muted">
              {tr("Seme usato: {seed}. Con lo stesso seme i risultati sono identici.", {
                seed: result.seed,
              })}
            </p>
            <div className="grid grid-cols-2 gap-5 md:grid-cols-4">
              <Stat
                label={tr("Numero FIRE")}
                value={<Money value={result.fire_number} privacy={privacy} />}
                note={tr("Spese annue ÷ {rate}", { rate: result.withdrawal_rate_percent })}
              />
              <Stat
                label={tr("Probabilità di successo FIRE")}
                value={privacy ? "•••••" : formatPercentText(result.success_probability)}
                note={
                  privacy
                    ? undefined
                    : tr("Intervallo 95%: {low} – {high}", {
                        low: result.success_rate_ci95_low,
                        high: result.success_rate_ci95_high,
                      })
                }
              />
              <Stat
                label={tr("Anni mediani a FIRE")}
                value={
                  result.median_years_to_fire === null
                    ? tr("non raggiunto")
                    : tr("{n} anni", { n: result.median_years_to_fire })
                }
                note={
                  result.median_fire_age === null
                    ? tr("Raggiunto nel {share} degli scenari", {
                        share: result.fire_reached_probability,
                      })
                    : tr("Età {age} · raggiunto nel {share} degli scenari", {
                        age: result.median_fire_age,
                        share: result.fire_reached_probability,
                      })
                }
              />
              <Stat
                label={tr("Capitale mediano all'indipendenza")}
                value={<Money value={result.p50_at_independence} privacy={privacy} />}
                note={tr("Età {age} · {n} simulazioni", {
                  age: result.independence_age,
                  n: result.scenarios,
                })}
              />
            </div>

            <div className="mt-5 grid grid-cols-2 gap-5 md:grid-cols-4">
              <Stat
                label={tr("Prelievo mensile sostenibile")}
                value={<Money value={result.sustainable_monthly_withdrawal} privacy={privacy} />}
                note={tr("Capitale richiesto: {value}", {
                  value: privacy ? "•••••" : result.required_capital_at_independence.text,
                })}
              />
              <Stat
                label={tr("Distanza dal capitale richiesto")}
                value={<Money value={result.funding_gap} privacy={privacy} />}
                tone={result.funding_gap.minor > 0 ? "warn" : "pos"}
                note={
                  result.median_depletion_age
                    ? tr("Esaurimento mediano a {age} anni", { age: result.median_depletion_age })
                    : tr("Nessun esaurimento nella mediana")
                }
              />
              <Stat
                label={tr("Tasso di prelievo implicito")}
                value={result.implied_withdrawal_rate_percent ?? "—"}
                note={tr("Spese all'indipendenza ÷ capitale mediano nominale")}
              />
              <Stat
                label={tr("Numero FIRE nominale all'indipendenza")}
                value={
                  <Money value={result.fire_number_nominal_at_independence} privacy={privacy} />
                }
                note={tr("Età {age}", { age: result.independence_age })}
              />
            </div>

            <div className="mt-5 grid grid-cols-1 gap-3 md:grid-cols-2">
              <PercentileBlock
                title={tr("Patrimonio all'età di indipendenza")}
                p10={result.p10_at_independence}
                p50={result.p50_at_independence}
                p90={result.p90_at_independence}
                privacy={privacy}
              />
              <div className="rounded-lg border border-hairline p-3">
                <div className="label mb-2">{tr("Capitale all'indipendenza nominale · euro futuri")}</div>
                <div className="grid grid-cols-3 gap-2 text-[12px]">
                  <div>
                    <div className="text-muted">{tr("10° percentile")}</div>
                    <Money value={result.p10_at_independence_nominal} privacy={privacy} />
                  </div>
                  <div>
                    <div className="text-muted">{tr("Mediana")}</div>
                    <Money value={result.p50_at_independence_nominal} privacy={privacy} />
                  </div>
                  <div>
                    <div className="text-muted">{tr("90° percentile")}</div>
                    <Money value={result.p90_at_independence_nominal} privacy={privacy} />
                  </div>
                </div>
              </div>
            </div>

            <div className="mt-3 grid grid-cols-1 gap-3 md:grid-cols-2">
              <PercentileBlock
                title={tr("Capitale finale reale · euro di oggi")}
                p10={result.p10_final}
                p50={result.p50_final}
                p90={result.p90_final}
                privacy={privacy}
              />
              <PercentileBlock
                title={tr("Capitale finale nominale · euro futuri")}
                p10={result.p10_final_nominal}
                p50={result.p50_final_nominal}
                p90={result.p90_final_nominal}
                privacy={privacy}
              />
            </div>

            <details className="mt-4 rounded-lg border border-hairline px-3 py-2">
              <summary className="cursor-pointer text-[12px] text-ink-2">
                {tr("Sensibilità all'allocazione azionaria")}
              </summary>
              <table className="mt-2 grid" aria-label={tr("Sensibilità all'allocazione azionaria")}>
                <thead>
                  <tr>
                    <th>{it.nav.allocation}</th>
                    <th className="text-right">{tr("Probabilità di successo")}</th>
                    <th className="text-right">{tr("Mediana")}</th>
                  </tr>
                </thead>
                <tbody>
                  {result.heatmap.cells.map((cell) => (
                    <tr key={cell.equity_percent}>
                      <td className="tnum text-[12px]">
                        {cell.equity_percent}% / {cell.bond_percent}%
                      </td>
                      <td className="tnum text-right text-[12px]">
                        {privacy ? "•••••" : formatPercentText(cell.success_probability)}
                      </td>
                      <td className="text-right">
                        <Money value={cell.p50_final} privacy={privacy} className="text-[12px]" />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </details>

            <details className="mt-3 rounded-lg border border-hairline px-3 py-2">
              <summary className="cursor-pointer text-[12px] text-ink-2">
                {tr("Assunzioni usate")}
              </summary>
              <dl className="mt-2 grid grid-cols-1 gap-x-6 gap-y-1 text-[11px] md:grid-cols-2">
                {[
                  [tr("Modello"), result.assumptions.model],
                  [
                    tr("Rendimento atteso azioni %"),
                    `${result.assumptions.expected_equity_return_percent}%`,
                  ],
                  [
                    tr("Volatilità azioni %"),
                    `${result.assumptions.equity_volatility_percent}%`,
                  ],
                  [
                    tr("Rendimento atteso bond %"),
                    `${result.assumptions.expected_bond_return_percent}%`,
                  ],
                  [
                    tr("Volatilità bond %"),
                    `${result.assumptions.bond_volatility_percent}%`,
                  ],
                  [tr("Inflazione"), `${result.assumptions.inflation_percent}%`],
                  [tr("Tasso di prelievo"), `${result.assumptions.withdrawal_rate_percent}%`],
                  [
                    tr("Capitale e spese"),
                    privacy
                      ? "•••••"
                      : `${result.assumptions.initial.text} · ${result.assumptions.annual_expenses.text}`,
                  ],
                  [
                    tr("Pensione"),
                    privacy
                      ? "•••••"
                      : `${result.assumptions.pension_monthly.text} · ${result.assumptions.pension_age}`,
                  ],
                  [
                    tr("Simulazioni e seme"),
                    `${result.assumptions.scenarios} · ${result.assumptions.seed}`,
                  ],
                ].map(([label, value]) => (
                  <div key={label} className="flex items-baseline justify-between gap-3">
                    <dt className="text-muted">{label}</dt>
                    <dd className="tnum text-right">{value}</dd>
                  </div>
                ))}
              </dl>
            </details>

            <details className="mt-3 rounded-lg border border-hairline px-3 py-2">
              <summary className="cursor-pointer text-[12px] text-ink-2">
                {tr("Traiettoria e probabilità di solvibilità")}
              </summary>
              <table className="mt-2 grid" aria-label={tr("Traiettoria FIRE")}>
                <thead>
                  <tr>
                    <th>{tr("Età")}</th>
                    <th className="text-right">{tr("10° percentile")}</th>
                    <th className="text-right">{tr("Mediana")}</th>
                    <th className="text-right">{tr("90° percentile")}</th>
                    <th className="text-right">{tr("Solvibilità")}</th>
                  </tr>
                </thead>
                <tbody>
                  {pathRows?.map((point) => (
                    <tr key={point.age}>
                      <td className="tnum text-[12px]">{point.age}</td>
                      <td className="text-right">
                        <Money value={point.p10} privacy={privacy} className="text-[12px]" />
                      </td>
                      <td className="text-right">
                        <Money value={point.median} privacy={privacy} className="text-[12px]" />
                      </td>
                      <td className="text-right">
                        <Money value={point.p90} privacy={privacy} className="text-[12px]" />
                      </td>
                      <td className="tnum text-right text-[12px] text-ink-2">
                        {privacy ? "•••••" : formatPercentText(point.survival)}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </details>

            <p className="mt-4 flex items-start gap-1.5 text-[11px] leading-relaxed text-muted">
              <Icon name="alert" size={13} />
              {tr(result.disclaimer)}
            </p>
          </div>
        )}
      </Card>
    </div>
  );
}
