import { useEffect, useState } from "react";
import type {
  DemoBundle,
  MifidAdequacyDto,
  MifidAdequacyRequest,
  PeriodBundle,
} from "../bindings.specta";
import { runMifidAdequacy } from "../lib/backend";
import { tr } from "../lib/i18n";
import { Card } from "./Card";
import { Money } from "./Money";

function majorText(minor: number): string {
  return (minor / 100).toFixed(2).replace(".", ",");
}

function defaultRequest(bundle: DemoBundle, period: PeriodBundle): MifidAdequacyRequest {
  const netWorth = Math.max(0, bundle.wealth.net_worth.net.minor);
  const annualIncome = period.analysis.monthly.reduce(
    (total, flow) => total + Math.max(0, flow.income.minor),
    0,
  );
  return {
    as_of: bundle.portfolio.as_of,
    net_worth: majorText(netWorth),
    annual_income: majorText(annualIncome),
    annual_expenses: majorText(Math.max(0, bundle.planning.annual_expenses.minor)),
    liquidity_reserve: majorText(Math.max(0, bundle.wealth.net_worth.liquid.minor)),
    investment_horizon_years: 8,
    risk_tolerance: 4,
    loss_capacity: majorText(Math.round(netWorth * 0.1)),
    objective: "growth",
    knowledge_equity: 2,
    knowledge_bonds: 2,
    knowledge_funds: 2,
    knowledge_complex: 1,
  };
}

function dataIssue(bundle: DemoBundle): string | null {
  if (bundle.wealth.net_worth.net.minor <= 0) {
    return tr(
      "Patrimonio netto non disponibile nel bundle: l'adeguatezza non parte e nessun valore viene inventato.",
    );
  }
  if (bundle.planning.annual_expenses.minor <= 0) {
    return tr(
      "Spese annuali non disponibili nel bundle: l'adeguatezza non parte e nessun valore viene inventato.",
    );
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

function NumberSelect({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: number;
  options: Array<{ value: number; label: string }>;
  onChange: (value: number) => void;
}) {
  return (
    <label>
      <span className="label">{label}</span>
      <select
        className="field mt-1 h-8"
        value={value}
        onChange={(event) => onChange(Number(event.target.value))}
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </label>
  );
}

function adequacyClass(adequacy: string): string {
  if (adequacy === "adequate") return "border-pos/30 bg-pos/10 text-pos";
  if (adequacy === "not_adequate") return "border-neg/30 bg-neg/10 text-neg";
  // Avviso sobrio: ocra su evidenziatore, la coppia verificata in contrast.test.ts.
  return "border-[color:var(--ocra-testo)] bg-[var(--evidenziatore)] text-[color:var(--ocra-testo)]";
}

function driftTone(drift: string): string {
  const numeric = Number(drift.replace("%", "").replace(",", "."));
  if (numeric > 0.001) return "text-ink";
  if (numeric < -0.001) return "text-ink";
  return "text-muted";
}

const objectiveOptions = [
  { value: "preservation", label: "Preservazione" },
  { value: "income", label: "Reddito" },
  { value: "growth", label: "Crescita" },
  { value: "speculation", label: "Speculazione" },
];

const knowledgeOptions = [
  { value: 0, label: "0 · nessuna" },
  { value: 1, label: "1 · base" },
  { value: 2, label: "2 · media" },
  { value: 3, label: "3 · buona" },
  { value: 4, label: "4 · approfondita" },
];

const riskOptions = Array.from({ length: 7 }, (_, index) => ({
  value: index + 1,
  label: `${index + 1} · ${["Prudente", "Conservatore", "Moderato", "Bilanciato", "Crescita", "Dinamico", "Aggressivo"][index]}`,
}));

export function MifidAdequacyPanel({
  bundle,
  period,
  privacy,
  initialResult,
}: {
  bundle: DemoBundle;
  period: PeriodBundle;
  privacy: boolean;
  initialResult?: MifidAdequacyDto;
}) {
  const unavailableReason = dataIssue(bundle);
  const [form, setForm] = useState<MifidAdequacyRequest>(() => defaultRequest(bundle, period));
  const [result, setResult] = useState<MifidAdequacyDto | null>(initialResult ?? null);
  const [busy, setBusy] = useState(!initialResult && !unavailableReason);
  const [error, setError] = useState<string | null>(unavailableReason);

  function update<K extends keyof MifidAdequacyRequest>(
    key: K,
    value: MifidAdequacyRequest[K],
  ) {
    setForm((current) => ({ ...current, [key]: value }));
  }

  async function run(request = form) {
    if (unavailableReason) {
      setError(unavailableReason);
      setBusy(false);
      return;
    }
    setBusy(true);
    setError(null);
    try {
      setResult(await runMifidAdequacy(request));
    } catch (cause) {
      setError(
        cause instanceof Error ? cause.message : tr("Calcolo dell'adeguatezza non riuscito."),
      );
    } finally {
      setBusy(false);
    }
  }

  useEffect(() => {
    if (unavailableReason || initialResult) return;
    void run(defaultRequest(bundle, period));
    // L'analisi parte con i dati reali del bundle; i ricalcoli sono espliciti.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <Card
      className="col-span-12"
      title={tr("Adeguatezza MiFID II")}
      hint={tr(
        "Profilo cliente 1–7, rischio effettivo del portafoglio, target e scostamenti · dati reali del workspace",
      )}
    >
      <div className="mb-4 flex flex-wrap items-center gap-3">
        <span
          className={`inline-flex items-center rounded-full border px-2.5 py-1 text-[11px] font-semibold ${
            result
              ? adequacyClass(result.adequacy)
              : "border-hairline bg-surface-2 text-muted"
          }`}
          role="status"
        >
          {result ? result.adequacy_label : busy ? tr("Calcolo in corso…") : tr("Da calcolare")}
        </span>
        {busy ? (
          <span role="status" className="text-[11px] text-muted">
            {tr("Calcolo dell'adeguatezza…")}
          </span>
        ) : null}
        {result ? (
          <span className="text-[11px] text-muted">
            {tr("Alla data {date} · portafoglio classificato {coverage}", {
              date: result.as_of,
              coverage: result.classified_weight,
            })}
          </span>
        ) : null}
        {error ? (
          <span role="alert" className="text-[11px] text-neg">
            {error}
          </span>
        ) : null}
      </div>

      <div className="grid grid-cols-2 gap-3 md:grid-cols-4 xl:grid-cols-6">
        <TextInput
          label={tr("Patrimonio netto (€)")}
          value={form.net_worth}
          onChange={(value) => update("net_worth", value)}
        />
        <TextInput
          label={tr("Reddito annuo (€)")}
          value={form.annual_income}
          onChange={(value) => update("annual_income", value)}
        />
        <TextInput
          label={tr("Spese annue (€)")}
          value={form.annual_expenses}
          onChange={(value) => update("annual_expenses", value)}
        />
        <TextInput
          label={tr("Riserva di liquidità (€)")}
          value={form.liquidity_reserve}
          onChange={(value) => update("liquidity_reserve", value)}
        />
        <TextInput
          label={tr("Perdita sopportabile (€)")}
          value={form.loss_capacity}
          onChange={(value) => update("loss_capacity", value)}
        />
        <label>
          <span className="label">{tr("Orizzonte (anni)")}</span>
          <input
            className="field mt-1 h-8 text-right"
            inputMode="numeric"
            value={form.investment_horizon_years}
            onChange={(event) =>
              update("investment_horizon_years", Number(event.target.value) || 0)
            }
          />
        </label>
        <NumberSelect
          label={tr("Tolleranza al rischio")}
          value={form.risk_tolerance}
          options={riskOptions}
          onChange={(value) => update("risk_tolerance", value)}
        />
        <label>
          <span className="label">{tr("Obiettivo")}</span>
          <select
            className="field mt-1 h-8"
            value={form.objective}
            onChange={(event) => update("objective", event.target.value)}
          >
            {objectiveOptions.map((option) => (
              <option key={option.value} value={option.value}>
                {option.label}
              </option>
            ))}
          </select>
        </label>
        <NumberSelect
          label={tr("Conoscenza azioni/ETF")}
          value={form.knowledge_equity}
          options={knowledgeOptions}
          onChange={(value) => update("knowledge_equity", value)}
        />
        <NumberSelect
          label={tr("Conoscenza obbligazioni")}
          value={form.knowledge_bonds}
          options={knowledgeOptions}
          onChange={(value) => update("knowledge_bonds", value)}
        />
        <NumberSelect
          label={tr("Conoscenza fondi")}
          value={form.knowledge_funds}
          options={knowledgeOptions}
          onChange={(value) => update("knowledge_funds", value)}
        />
        <NumberSelect
          label={tr("Conoscenza prodotti complessi")}
          value={form.knowledge_complex}
          options={knowledgeOptions}
          onChange={(value) => update("knowledge_complex", value)}
        />
      </div>

      <div className="mt-4 flex flex-wrap items-center gap-3">
        <button
          type="button"
          className="btn btn-primary h-8 px-3 text-[12px]"
          onClick={() => void run()}
          disabled={busy}
        >
          {busy ? tr("Calcolo…") : tr("Calcola adeguatezza")}
        </button>
        <span className="text-[11px] leading-relaxed text-muted">
          {tr(
            "Il calcolo è deterministico. Gli strumenti senza classe di rischio ricavabile dall'anagrafica restano non classificati.",
          )}
        </span>
      </div>

      {result ? (
        <div className="mt-6 space-y-5">
          <div className="grid grid-cols-2 gap-4 rounded-lg border border-hairline bg-surface-2/40 p-4 md:grid-cols-4">
            <div>
              <div className="label">{tr("Profilo cliente")}</div>
              <div className="mt-1 text-[26px] font-semibold leading-none">
                {result.client_score}
                <span className="text-[14px] text-muted">/7</span>
              </div>
              <div className="mt-1 text-[12px] text-ink-2">{result.client_category}</div>
            </div>
            <div>
              <div className="label">{tr("Rischio portafoglio")}</div>
              <div className="mt-1 text-[26px] font-semibold leading-none">
                {result.portfolio_class ?? "—"}
                <span className="text-[14px] text-muted">/7</span>
              </div>
              <div className="mt-1 text-[12px] text-ink-2">
                {result.portfolio_score
                  ? tr("Media ponderata {score}", { score: result.portfolio_score })
                  : tr("Non calcolabile")}
              </div>
            </div>
            <div>
              <div className="label">{tr("Copertura classificata")}</div>
              <div className="mt-1 text-[26px] font-semibold leading-none">
                {result.classified_weight}
              </div>
              <div className="mt-1 text-[12px] text-ink-2">
                {tr("Non classificato: {value}", { value: result.unclassified_weight })}
              </div>
            </div>
            <div>
              <div className="label">{tr("Perdita teorica di scenario")}</div>
              <div className="mt-1 text-[20px] font-semibold leading-tight">
                {result.max_theoretical_loss ? (
                  <Money value={result.max_theoretical_loss} privacy={privacy} />
                ) : (
                  tr("Non calcolabile")
                )}
              </div>
              <div className="mt-1 text-[12px] text-ink-2">
                {result.max_loss_ratio
                  ? tr("Sul portafoglio: {value}", { value: result.max_loss_ratio })
                  : tr("Orizzonte 0 o nessun valore classificato")}
              </div>
            </div>
          </div>

          <div className="grid gap-3 md:grid-cols-2">
            <div className="rounded-lg border border-hairline p-3">
              <div className="label">{tr("Esito e ragioni")}</div>
              <ul className="mt-2 space-y-1.5 text-[12px] leading-relaxed text-ink-2">
                {result.reasons.map((reason) => (
                  <li key={reason} className="flex gap-2">
                    <span className="mt-[6px] h-1.5 w-1.5 shrink-0 rounded-full bg-brand" />
                    <span>{reason}</span>
                  </li>
                ))}
              </ul>
            </div>
            <div className="rounded-lg border border-hairline p-3">
              <div className="label">{tr("Capacità di perdita")}</div>
              <div className="mt-2 text-[16px] font-semibold">
                <Money value={result.loss_capacity} privacy={privacy} />
              </div>
              <div className="mt-1 text-[12px] text-ink-2">
                {tr("Liquidità: {value}", {
                  value: result.liquidity_months ?? tr("non calcolabile"),
                })}
              </div>
              <p className="mt-2 text-[11px] leading-relaxed text-muted">
                {tr(
                  "La perdita teorica è uno scenario per classe di rischio, non una perdita massima legale né una previsione.",
                )}
              </p>
            </div>
          </div>

          <div>
            <div className="mb-2 flex flex-wrap items-baseline justify-between gap-2">
              <div className="text-[12px] font-semibold">{tr("Allocazione target e scostamenti")}</div>
              <div className="text-[11px] text-muted">
                {tr("Scostamento in punti percentuali: positivo = sovrappeso")}
              </div>
            </div>
            <div className="overflow-auto" role="region" aria-label={tr("Allocazione target e scostamenti")} tabIndex={0}>
              <table className="w-full min-w-[620px] grid text-[12px]">
                <thead>
                  <tr>
                    <th>{tr("Classe")}</th>
                    <th className="text-right">{tr("Attuale")}</th>
                    <th className="text-right">{tr("Target")}</th>
                    <th className="text-right">{tr("Scostamento")}</th>
                    <th className="text-right">{tr("Valore attuale")}</th>
                    <th className="text-right">{tr("Valore target")}</th>
                  </tr>
                </thead>
                <tbody>
                  {result.target_allocation.map((row) => (
                    <tr key={row.label}>
                      <td>{row.label}</td>
                      <td className="text-right">{row.current_weight}</td>
                      <td className="text-right">{row.target_weight}</td>
                      <td className={`text-right ${driftTone(row.drift)}`}>
                        {row.drift.replace("%", "")}{" "}
                        <span className="text-[10px] text-muted">{tr("pp")}</span>
                      </td>
                      <td className="text-right">
                        <Money value={row.current_value} privacy={privacy} />
                      </td>
                      <td className="text-right">
                        <Money value={row.target_value} privacy={privacy} />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>

          <div>
            <div className="mb-2 text-[12px] font-semibold">{tr("Strumenti e classificazione")}</div>
            <div className="overflow-auto" role="region" aria-label={tr("Strumenti e classificazione")} tabIndex={0}>
              <table className="w-full min-w-[760px] grid text-[12px]">
                <thead>
                  <tr>
                    <th>{tr("Strumento")}</th>
                    <th>{tr("Classe")}</th>
                    <th className="text-right">{tr("Valore")}</th>
                    <th className="text-right">{tr("Peso")}</th>
                    <th className="text-right">{tr("Rischio")}</th>
                    <th>{tr("Fonte / motivo")}</th>
                  </tr>
                </thead>
                <tbody>
                  {result.instruments.map((instrument) => (
                    <tr key={`${instrument.name}-${instrument.risk_class ?? "x"}`}>
                      <td>
                        <div className="font-560">{instrument.name}</div>
                        <div className="text-[11px] text-muted">{instrument.kind_label}</div>
                      </td>
                      <td>{instrument.asset_class ?? tr("Non classificato")}</td>
                      <td className="text-right">
                        <Money value={instrument.market_value} privacy={privacy} />
                      </td>
                      <td className="text-right">{instrument.weight}</td>
                      <td className="text-right">
                        {instrument.risk_class ? `${instrument.risk_class}/7` : tr("Non classificato")}
                      </td>
                      <td className="max-w-[320px] text-[11px] leading-relaxed text-muted">
                        {instrument.risk_source ?? instrument.unclassified_reason ?? "—"}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>

          <details className="rounded-lg border border-hairline p-3">
            <summary className="cursor-pointer text-[12px] font-semibold">
              {tr("Come è calcolato e dati usati")}
            </summary>
            <div className="mt-3 grid gap-4 md:grid-cols-2">
              <div>
                <div className="label">{tr("Componenti del profilo")}</div>
                <ul className="mt-2 space-y-2 text-[11px] leading-relaxed text-ink-2">
                  {result.client_components.map((component) => (
                    <li key={component.key}>
                      <span className="font-560">{component.label}</span>: {component.score}/7 —{" "}
                      {component.detail}
                    </li>
                  ))}
                </ul>
              </div>
              <div>
                <div className="label">{tr("Input usati")}</div>
                <p className="mt-2 text-[11px] leading-relaxed text-ink-2">
                  {tr(
                    "Patrimonio {net}; reddito {income}; spese {expenses}; liquidità {liquidity}; orizzonte {horizon} anni; tolleranza {tolerance}/7; perdita sopportabile {loss}; obiettivo {objective}; conoscenze {k1}/{k2}/{k3}/{k4} su 4.",
                    {
                      net: privacy ? "•••••" : form.net_worth,
                      income: privacy ? "•••••" : form.annual_income,
                      expenses: privacy ? "•••••" : form.annual_expenses,
                      liquidity: privacy ? "•••••" : form.liquidity_reserve,
                      horizon: form.investment_horizon_years,
                      tolerance: form.risk_tolerance,
                      loss: privacy ? "•••••" : form.loss_capacity,
                      objective: objectiveOptions.find((option) => option.value === form.objective)?.label ?? form.objective,
                      k1: form.knowledge_equity,
                      k2: form.knowledge_bonds,
                      k3: form.knowledge_funds,
                      k4: form.knowledge_complex,
                    },
                  )}
                </p>
                <div className="mt-3 text-[11px] leading-relaxed text-muted">
                  {tr(
                    "La classe di rischio deriva dall'anagrafica reale: asset_class, poi nome anagrafico solo per parole esplicite (azionario/obbligazionario/monetario), poi il tipo. Le regole 1–7, le soglie e i target sono assunzioni dichiarate: non sono l'SRI del KID.",
                  )}
                </div>
              </div>
            </div>
            <ul className="mt-4 space-y-1.5 border-t border-line pt-3 text-[11px] leading-relaxed text-muted">
              {result.assumptions.map((assumption) => (
                <li key={assumption}>• {assumption}</li>
              ))}
            </ul>
          </details>
        </div>
      ) : null}
    </Card>
  );
}
