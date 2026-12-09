import { useState } from "react";
import type { DemoBundle, MonteCarloDto, MonteCarloRequest } from "../bindings.specta";
import { runMonteCarlo } from "../lib/backend";
import { formatPercentText } from "../lib/format";
import { tr } from "../lib/i18n";
import { Card, Stat } from "./Card";
import { Icon } from "./Icons";
import { Money } from "./Money";

function majorText(minor: number): string {
  return (minor / 100).toFixed(2).replace(".", ",");
}

function requestFrom(result: MonteCarloDto): MonteCarloRequest {
  return {
    initial: majorText(result.initial.minor),
    monthly_contribution: majorText(result.monthly_contribution.minor),
    years: result.years,
    expected_return_percent: result.expected_return_percent,
    volatility_percent: result.volatility_percent,
    inflation_percent: result.inflation_percent,
    target: majorText(result.target.minor),
    scenarios: result.scenarios,
    seed: result.seed,
  };
}

export function MonteCarloPanel({
  bundle,
  privacy,
}: {
  bundle: DemoBundle;
  privacy: boolean;
}) {
  const [form, setForm] = useState<MonteCarloRequest>(() =>
    requestFrom(bundle.planning.monte_carlo),
  );
  const [result, setResult] = useState<MonteCarloDto>(bundle.planning.monte_carlo);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  function update<K extends keyof MonteCarloRequest>(key: K, value: MonteCarloRequest[K]) {
    setForm((current) => ({ ...current, [key]: value }));
  }

  async function run() {
    setBusy(true);
    setError(null);
    try {
      setResult(await runMonteCarlo(form));
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : tr("Simulazione non riuscita."));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Card
      className="col-span-12"
      title={tr("Monte Carlo")}
      hint={tr("Scenario simulato, non una previsione: modifica le ipotesi e confronta i percentili.")}
    >
      <div className="grid grid-cols-2 gap-3 md:grid-cols-4 xl:grid-cols-5">
        <label>
          <span className="label">{tr("Capitale iniziale")}</span>
          <input
            className="field mt-1 h-8 text-right"
            inputMode="decimal"
            value={form.initial}
            onChange={(event) => update("initial", event.target.value)}
          />
        </label>
        <label>
          <span className="label">{tr("Versamento mensile")}</span>
          <input
            className="field mt-1 h-8 text-right"
            inputMode="decimal"
            value={form.monthly_contribution}
            onChange={(event) => update("monthly_contribution", event.target.value)}
          />
        </label>
        <label>
          <span className="label">{tr("Obiettivo")}</span>
          <input
            className="field mt-1 h-8 text-right"
            inputMode="decimal"
            value={form.target}
            onChange={(event) => update("target", event.target.value)}
          />
        </label>
        <label>
          <span className="label">{tr("Orizzonte (anni)")}</span>
          <input
            className="field mt-1 h-8 text-right"
            inputMode="numeric"
            value={form.years}
            onChange={(event) => update("years", Number(event.target.value) || 0)}
          />
        </label>
        <label>
          <span className="label">{tr("Rendimento atteso %")}</span>
          <input
            className="field mt-1 h-8 text-right"
            inputMode="decimal"
            value={form.expected_return_percent}
            onChange={(event) => update("expected_return_percent", event.target.value)}
          />
        </label>
        <label>
          <span className="label">{tr("Volatilità %")}</span>
          <input
            className="field mt-1 h-8 text-right"
            inputMode="decimal"
            value={form.volatility_percent}
            onChange={(event) => update("volatility_percent", event.target.value)}
          />
        </label>
        <label>
          <span className="label">{tr("Inflazione %")}</span>
          <input
            className="field mt-1 h-8 text-right"
            inputMode="decimal"
            value={form.inflation_percent}
            onChange={(event) => update("inflation_percent", event.target.value)}
          />
        </label>
        <label>
          <span className="label">{tr("Simulazioni")}</span>
          <input
            className="field mt-1 h-8 text-right"
            inputMode="numeric"
            value={form.scenarios}
            onChange={(event) => update("scenarios", Number(event.target.value) || 0)}
          />
        </label>
        <label>
          <span className="label">{tr("Seme")}</span>
          <input
            className="field mt-1 h-8 text-right"
            inputMode="numeric"
            value={form.seed}
            onChange={(event) => update("seed", Number(event.target.value) || 0)}
          />
        </label>
        <div className="flex items-end">
          <button
            type="button"
            className="btn h-8 w-full text-[12px]"
            disabled={busy}
            onClick={() => void run()}
          >
            {busy ? tr("Calcolo…") : tr("Simula")}
          </button>
        </div>
      </div>

      {error && (
        <p role="alert" className="mt-3 flex items-start gap-1.5 text-[12px] text-neg">
          <Icon name="alert" size={13} />
          {error}
        </p>
      )}

      <div className="mt-5 border-t border-line pt-4">
        <div className="grid grid-cols-2 gap-5 md:grid-cols-4">
          <Stat
            label={tr("Probabilità di successo")}
            value={privacy ? "•••••" : formatPercentText(result.success_probability)}
            note={
              privacy
                ? undefined
                : tr("Intervallo 95%: {low} – {high}", {
                    low: formatPercentText(result.success_rate_ci95_low),
                    high: formatPercentText(result.success_rate_ci95_high),
                  })
            }
          />
          <Stat
            label={tr("10° percentile")}
            value={<Money value={result.p10} privacy={privacy} />}
            note={tr("Scenari sfavorevoli")}
          />
          <Stat
            label={tr("Mediana")}
            value={<Money value={result.p50} privacy={privacy} />}
            note={tr("{n} simulazioni, seme {seed}", {
              n: result.scenarios,
              seed: result.seed,
            })}
          />
          <Stat
            label={tr("90° percentile")}
            value={<Money value={result.p90} privacy={privacy} />}
            note={tr("Scenari favorevoli")}
          />
        </div>
        <p className="mt-4 flex items-start gap-1.5 text-[11px] leading-relaxed text-muted">
          <Icon name="alert" size={13} />
          {tr(result.disclaimer)}
        </p>
      </div>
    </Card>
  );
}
