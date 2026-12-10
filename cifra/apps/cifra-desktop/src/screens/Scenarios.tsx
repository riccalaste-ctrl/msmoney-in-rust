import { useEffect, useRef, useState } from "react";

import type { ScreenProps } from "../App";
import type {
  ScenarioCompareDto,
  ScenarioCompareRequest,
  ScenarioInputDto,
  ScenarioMonteCarloRequest,
  ScenarioRunDto,
  ScenarioSaveRequest,
  ScenarioYearDto,
  ShockDto,
  ShockInputDto,
} from "../bindings.specta";
import { Simulatore } from "../components/EditorialTemplates";
import { Money, signed } from "../components/Money";
import { deleteScenario, runScenarioCompare, saveScenario } from "../lib/backend";
import { formatDate, parseLocalizedNumber } from "../lib/format";
import { it } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function emptyToNull(value: string): string | null {
  const trimmed = value.trim();
  return trimmed === "" ? null : trimmed;
}

function emptyToNullNumber(value: string): number | null {
  const trimmed = value.trim();
  if (trimmed === "") return null;
  const parsed = Number(trimmed.replace(",", "."));
  return Number.isFinite(parsed) ? parsed : null;
}

/** Uno shock del costruttore: gli stessi campi della richiesta, in testo. */
export type ShockForm = {
  kind: string;
  amount: string;
  pct: string;
  start_year: string;
  duration_years: string;
  recovery_pct: string;
  recovery_year: string;
};

/**
 * Scelta di una corsa: "" = Piano, "saved:<id>" = scenario salvato,
 * "preset:<nome>" = modello predefinito (ad hoc), "custom" = costruttore.
 */
export type ScenariosForm = {
  a_choice: string;
  b_choice: string;
  name: string;
  note: string;
  shocks: ShockForm[];
  edit_id: string | null;
  mc_scenarios: string;
  mc_seed: string;
  mc_equity_vol: string;
  mc_bond_vol: string;
};

export function shockFormDefaults(): ShockForm {
  return {
    kind: "income-loss",
    amount: "",
    pct: "",
    start_year: "1",
    duration_years: "",
    recovery_pct: "",
    recovery_year: "",
  };
}

export function scenariosDefaults(): ScenariosForm {
  return {
    a_choice: "",
    b_choice: "",
    name: "",
    note: "",
    shocks: [shockFormDefaults()],
    edit_id: null,
    mc_scenarios: "",
    mc_seed: "",
    mc_equity_vol: "",
    mc_bond_vol: "",
  };
}

export function shockFormFromDto(shock: ShockDto): ShockForm {
  return {
    kind: shock.kind,
    amount: shock.amount ? String(shock.amount.minor / 100) : "",
    pct: shock.pct ?? "",
    start_year: String(shock.start_year),
    duration_years: shock.duration_years === null ? "" : String(shock.duration_years),
    recovery_pct: shock.recovery_pct ?? "",
    recovery_year: shock.recovery_year === null ? "" : String(shock.recovery_year),
  };
}

/** Etichette dei tipi di shock: solo dal catalogo i18n, mai hardcoded. */
function shockKindOptions(): Array<[string, string]> {
  return [
    ["income-loss", it.scenarios.kindIncomeLoss],
    ["spending-rise", it.scenarios.kindSpendingRise],
    ["one-off", it.scenarios.kindOneOff],
    ["market-crash", it.scenarios.kindMarketCrash],
    ["inflation-rise", it.scenarios.kindInflationRise],
    ["return-drop", it.scenarios.kindReturnDrop],
  ];
}

/** Campi usati da ciascun tipo di shock (E2, E4): gli altri restano vuoti. */
function shockUsesAmount(kind: string): boolean {
  return kind === "income-loss" || kind === "spending-rise" || kind === "one-off";
}

function shockUsesPct(kind: string): boolean {
  return kind === "market-crash" || kind === "inflation-rise" || kind === "return-drop";
}

function shockUsesDuration(kind: string): boolean {
  return kind === "income-loss" || kind === "spending-rise" || kind === "inflation-rise" || kind === "return-drop";
}

function shockUsesRecovery(kind: string): boolean {
  return kind === "market-crash";
}

/**
 * Controllo di forma prima di chiamare il motore: nessun calcolo
 * finanziario, solo messaggi espliciti per i parametri non validi.
 */
function validateShock(shock: ShockForm): string | null {
  const start = emptyToNullNumber(shock.start_year);
  if (start === null || !Number.isInteger(start) || start < 1) {
    return it.scenarios.invalidYears;
  }
  if (shockUsesAmount(shock.kind)) {
    const amount = parseLocalizedNumber(shock.amount);
    if (amount === null) return it.scenarios.invalidNumbers;
    if (shock.kind === "one-off" ? amount === 0 : amount <= 0) {
      return it.scenarios.invalidNumbers;
    }
  }
  if (shockUsesPct(shock.kind)) {
    const pct = parseLocalizedNumber(shock.pct);
    if (pct === null || pct < 0 || pct > 100) return it.scenarios.invalidPercents;
    if ((shock.kind === "inflation-rise" || shock.kind === "return-drop") && pct <= 0) {
      return it.scenarios.invalidPercents;
    }
  }
  if (shockUsesDuration(shock.kind) && shock.duration_years.trim() !== "") {
    const duration = emptyToNullNumber(shock.duration_years);
    if (duration === null || !Number.isInteger(duration) || duration < 1) {
      return it.scenarios.invalidYears;
    }
  }
  if (shockUsesRecovery(shock.kind)) {
    const hasPct = shock.recovery_pct.trim() !== "";
    const hasYear = shock.recovery_year.trim() !== "";
    if (hasPct !== hasYear) return it.scenarios.invalidRecovery;
    if (hasPct) {
      const recovery = parseLocalizedNumber(shock.recovery_pct);
      if (recovery === null || recovery <= 0 || recovery > 100) {
        return it.scenarios.invalidPercents;
      }
      const year = emptyToNullNumber(shock.recovery_year);
      if (year === null || !Number.isInteger(year) || year <= start) {
        return it.scenarios.invalidYears;
      }
    }
  }
  return null;
}

function validateBuilder(form: ScenariosForm): string | null {
  for (const shock of form.shocks) {
    const issue = validateShock(shock);
    if (issue) return issue;
  }
  return null;
}

function shockToInput(shock: ShockForm): ShockInputDto {
  return {
    id: null,
    kind: shock.kind,
    amount: shockUsesAmount(shock.kind) ? emptyToNull(shock.amount) : null,
    pct: shockUsesPct(shock.kind) ? emptyToNull(shock.pct) : null,
    start_year: emptyToNullNumber(shock.start_year) ?? 1,
    duration_years: shockUsesDuration(shock.kind)
      ? emptyToNullNumber(shock.duration_years)
      : null,
    recovery_pct: shockUsesRecovery(shock.kind) ? emptyToNull(shock.recovery_pct) : null,
    recovery_year: shockUsesRecovery(shock.kind)
      ? emptyToNullNumber(shock.recovery_year)
      : null,
  };
}

function builderToInput(form: ScenariosForm): ScenarioInputDto {
  return {
    id: form.edit_id,
    name: form.name.trim() === "" ? it.scenarios.customName : form.name.trim(),
    note: emptyToNull(form.note),
    shocks: form.shocks.map(shockToInput),
  };
}

function toCompareRequest(
  form: ScenariosForm,
  asOf: string,
  data: ScenarioCompareDto | null,
): ScenarioCompareRequest {
  const savedId = (choice: string): string | null =>
    choice.startsWith("saved:") ? choice.slice("saved:".length) : null;
  const preset = (choice: string): ScenarioInputDto | null => {
    if (!choice.startsWith("preset:")) return null;
    const name = choice.slice("preset:".length);
    const found = data?.presets.find((item) => item.name === name);
    if (!found) return null;
    return {
      id: null,
      name: found.name,
      note: found.note,
      shocks: found.shocks.map((shock) => ({
        id: null,
        kind: shock.kind,
        amount: shock.amount ? String(shock.amount.minor / 100) : null,
        pct: shock.pct,
        start_year: shock.start_year,
        duration_years: shock.duration_years,
        recovery_pct: shock.recovery_pct,
        recovery_year: shock.recovery_year,
      })),
    };
  };
  const mcEmpty =
    form.mc_scenarios.trim() === "" &&
    form.mc_seed.trim() === "" &&
    form.mc_equity_vol.trim() === "" &&
    form.mc_bond_vol.trim() === "";
  const monteCarlo: ScenarioMonteCarloRequest | null = mcEmpty
    ? null
    : {
        scenarios: emptyToNullNumber(form.mc_scenarios),
        seed: emptyToNullNumber(form.mc_seed),
        equity_share_percent: null,
        equity_volatility_percent: emptyToNull(form.mc_equity_vol),
        bond_volatility_percent: emptyToNull(form.mc_bond_vol),
        expected_equity_return_percent: null,
        expected_bond_return_percent: null,
      };
  return {
    as_of: asOf,
    initial_capital: null,
    base_income: null,
    base_spending: null,
    net_return_percent: null,
    inflation_percent: null,
    horizon_years: null,
    events: [],
    scenario_a_id: savedId(form.a_choice),
    scenario_b_id: savedId(form.b_choice),
    scenario_a: null,
    scenario_b:
      form.b_choice === "custom"
        ? builderToInput(form)
        : preset(form.b_choice),
    monte_carlo: monteCarlo,
  };
}

/** Due curve sullo stesso orizzonte e sugli stessi assi: A continua, B tratteggiata. */
function CompareCurves({
  runA,
  runB,
  privacy,
}: {
  runA: ScenarioRunDto;
  runB: ScenarioRunDto;
  privacy: boolean;
}) {
  if (privacy) {
    return (
      <p className="text-[12px] text-muted" data-scenarios-curve-hidden="1">
        {it.scenarios.curveHidden}
      </p>
    );
  }
  const width = 600;
  const height = 200;
  const years = runB.years;
  const max = Math.max(
    ...runA.years.map((year) => year.end.minor),
    ...years.map((year) => year.end.minor),
    1,
  );
  const points = (run: ScenarioRunDto) =>
    run.years.map((year, index) => {
      const x =
        run.years.length === 1
          ? width / 2
          : (index / (run.years.length - 1)) * (width - 20) + 10;
      const y = height - 10 - (year.end.minor / max) * (height - 30);
      return { x, y, year };
    });
  const line = (run: ScenarioRunDto) =>
    points(run)
      .map((point) => `${point.x.toFixed(1)},${point.y.toFixed(1)}`)
      .join(" ");
  return (
    <div className="grid gap-1">
      <svg
        viewBox={`0 0 ${width} ${height}`}
        className="h-[200px] w-full"
        role="img"
        aria-label={it.scenarios.curveLabel}
        data-scenarios-curve="1"
      >
        <polyline points={line(runA)} fill="none" stroke="currentColor" strokeWidth="2" />
        <polyline
          points={line(runB)}
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeDasharray="6 4"
        />
        {points(runB)
          .filter((point) => point.year.active_shocks.length > 0)
          .map((point) => (
            <g key={point.year.year}>
              <circle cx={point.x} cy={point.y} r="5" fill="currentColor" />
              <text
                x={point.x}
                y={point.y - 10}
                textAnchor="middle"
                fontSize="11"
                fill="currentColor"
              >
                {point.year.active_shocks.length}
              </text>
            </g>
          ))}
      </svg>
      <p className="text-[11px] text-muted">
        {it.scenarios.curveLegendA}: {runA.label} · {it.scenarios.curveLegendB}: {runB.label}
      </p>
    </div>
  );
}

/** Tabella anno per anno: vista tabellare alternativa alle curve (obbligatoria). */
function CompareTable({
  runA,
  runB,
  privacy,
}: {
  runA: ScenarioRunDto;
  runB: ScenarioRunDto;
  privacy: boolean;
}) {
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-[12px]" data-scenarios-years-table="1">
        <caption className="sr-only">{it.scenarios.yearsCaption}</caption>
        <thead>
          <tr className="border-b border-line text-left text-muted">
            <th scope="col" className="py-1 pr-2 font-normal">{it.scenarios.year}</th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">{runA.label}</th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">{runB.label}</th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">{it.scenarios.difference}</th>
            <th scope="col" className="py-1 font-normal">{it.scenarios.activeShocks}</th>
          </tr>
        </thead>
        <tbody>
          {runB.years.map((year: ScenarioYearDto, index: number) => {
            const plan = runA.years[index];
            const diff = plan ? year.end.minor - plan.end.minor : 0;
            return (
              <tr
                key={year.year}
                className="border-b border-line/60 last:border-b-0"
                data-scenarios-year={year.year}
                data-scenarios-year-calendar={year.calendar_year}
                data-scenarios-year-a-minor={plan ? plan.end.minor : ""}
                data-scenarios-year-b-minor={year.end.minor}
                data-scenarios-year-diff-minor={diff}
                data-scenarios-year-shocks={year.active_shocks.join(",")}
              >
                <th scope="row" className="tnum whitespace-nowrap py-1 pr-2 text-left font-normal">
                  {year.calendar_year}
                </th>
                <td className="tnum py-1 pr-2 text-right">
                  {plan ? <Money value={plan.end} privacy={privacy} /> : "—"}
                </td>
                <td className="tnum py-1 pr-2 text-right">
                  <Money value={year.end} privacy={privacy} />
                </td>
                <td className="tnum py-1 pr-2 text-right">
                  {diff === 0 ? (
                    "—"
                  ) : (
                    <span className={diff > 0 ? "text-pos" : "text-neg"}>
                      {signed(
                        { minor: diff, currency: year.end.currency, text: "" },
                        privacy,
                      )}
                    </span>
                  )}
                </td>
                <td className="py-1">
                  {year.active_shocks.length > 0 ? `● ${year.active_shocks.length}` : "—"}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}

/** Riepilogo: finale B con, accanto, finale del piano e impatto. */
function SummaryBlock({
  data,
  privacy,
}: {
  data: ScenarioCompareDto;
  privacy: boolean;
}) {
  const runB = data.run_b;
  return (
    <dl
      className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-4"
      data-scenarios-summary="1"
      data-scenarios-final-minor={runB.totals.final_capital.minor}
      data-scenarios-plan-final-minor={runB.totals.plan_final.minor}
      data-scenarios-impact-minor={runB.totals.impact.minor}
      data-scenarios-impact-rates-minor={runB.totals.impact_at_scenario_rates.minor}
      data-scenarios-final-real-minor={runB.totals.final_real.minor}
    >
      <div>
        <dt className="label">{runB.label}</dt>
        <dd className="tnum mt-0.5">
          <Money value={runB.totals.final_capital} privacy={privacy} />
        </dd>
      </div>
      <div>
        <dt className="label">{it.scenarios.planFinal}</dt>
        <dd className="tnum mt-0.5">
          <Money value={runB.totals.plan_final} privacy={privacy} />
        </dd>
      </div>
      <div>
        <dt className="label">{it.scenarios.impact}</dt>
        <dd className="tnum mt-0.5">
          <span
            className={
              runB.totals.impact.minor > 0
                ? "text-pos"
                : runB.totals.impact.minor < 0
                  ? "text-neg"
                  : ""
            }
          >
            {signed(runB.totals.impact, privacy)}
          </span>
        </dd>
      </div>
      <div>
        <dt className="label">{it.scenarios.finalReal}</dt>
        <dd className="tnum mt-0.5">
          <Money value={runB.totals.final_real} privacy={privacy} />
        </dd>
      </div>
    </dl>
  );
}

export function ScenariosView({
  data,
  form,
  privacy = false,
  busy = false,
  ready = false,
  error = null,
  asOf,
  onFormChange,
  onSubmit,
  onReset,
  onSave,
  onDelete,
  onEditSaved,
  onRetry = () => {},
  saving = false,
  saveError = null,
  standalone = false,
}: {
  data: ScenarioCompareDto | null;
  form: ScenariosForm;
  privacy?: boolean;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onFormChange: (next: ScenariosForm) => void;
  onSubmit: () => void;
  onReset: () => void;
  onSave: () => void;
  onDelete: () => void;
  onEditSaved: (id: string) => void;
  onRetry?: () => void;
  saving?: boolean;
  saveError?: string | null;
  standalone?: boolean;
}) {
  function update<K extends keyof ScenariosForm>(key: K, value: ScenariosForm[K]) {
    onFormChange({ ...form, [key]: value });
  }

  function updateShock(index: number, patch: Partial<ShockForm>) {
    const shocks = form.shocks.map((shock, i) =>
      i === index ? { ...shock, ...patch } : shock,
    );
    onFormChange({ ...form, shocks });
  }

  function addShock() {
    onFormChange({ ...form, shocks: [...form.shocks, shockFormDefaults()] });
  }

  function removeShock(index: number) {
    if (form.shocks.length <= 1) return;
    onFormChange({
      ...form,
      shocks: form.shocks.filter((_, i) => i !== index),
    });
  }

  const savedOptions =
    data?.scenarios.map((item) => ({ value: `saved:${item.id}`, label: item.name })) ?? [];
  const presetOptions =
    data?.presets.map((item) => ({ value: `preset:${item.name}`, label: item.name })) ?? [];
  const bOptions = [
    { value: "", label: it.scenarios.plan },
    ...savedOptions,
    ...presetOptions,
    { value: "custom", label: it.scenarios.custom },
  ];
  const aOptions = [
    { value: "", label: it.scenarios.plan },
    ...savedOptions,
  ];
  const canDelete =
    form.b_choice.startsWith("saved:") || form.edit_id !== null;

  const parameters = (
    <div className="grid gap-3">
      <label>
        <span className="label">{it.scenarios.scenarioA}</span>
        <select
          className="field mt-1 h-8 w-full"
          value={form.a_choice}
          onChange={(event) => update("a_choice", event.target.value)}
          data-scenarios-field="a_choice"
        >
          {aOptions.map((option) => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
      </label>
      <label>
        <span className="label">{it.scenarios.scenarioB}</span>
        <select
          className="field mt-1 h-8 w-full"
          value={form.b_choice}
          onChange={(event) => update("b_choice", event.target.value)}
          data-scenarios-field="b_choice"
        >
          {bOptions.map((option) => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
      </label>
      <div className="grid gap-2 border-t border-line pt-3">
        <h3 className="text-[12px] font-560">{it.scenarios.builder}</h3>
        <label>
          <span className="label">{it.scenarios.scenarioName}</span>
          <input
            className="field mt-1 h-8 w-full"
            value={form.name}
            onChange={(event) => update("name", event.target.value)}
            data-scenarios-field="name"
          />
        </label>
        <label>
          <span className="label">{it.scenarios.scenarioNote}</span>
          <input
            className="field mt-1 h-8 w-full"
            value={form.note}
            onChange={(event) => update("note", event.target.value)}
            data-scenarios-field="note"
          />
        </label>
        {form.shocks.map((shock, index) => (
          <fieldset
            key={index}
            className="grid gap-2 border border-line p-2"
            data-scenarios-shock={index}
            data-scenarios-shock-kind={shock.kind}
          >
            <legend className="text-[11px] text-muted">
              {it.scenarios.shock} {index + 1}
            </legend>
            <label>
              <span className="label">{it.scenarios.shockKind}</span>
              <select
                className="field mt-1 h-8 w-full"
                value={shock.kind}
                onChange={(event) => updateShock(index, { kind: event.target.value })}
                data-scenarios-shock-field="kind"
              >
                {shockKindOptions().map(([value, label]) => (
                  <option key={value} value={value}>
                    {label}
                  </option>
                ))}
              </select>
            </label>
            {shockUsesAmount(shock.kind) && (
              <label>
                <span className="label">{it.scenarios.shockAmount}</span>
                <input
                  className="field mt-1 h-8 w-full text-right tnum"
                  inputMode="decimal"
                  value={shock.amount}
                  onChange={(event) => updateShock(index, { amount: event.target.value })}
                  data-scenarios-shock-field="amount"
                />
              </label>
            )}
            {shockUsesPct(shock.kind) && (
              <label>
                <span className="label">{it.scenarios.shockPct}</span>
                <input
                  className="field mt-1 h-8 w-full text-right tnum"
                  inputMode="decimal"
                  value={shock.pct}
                  onChange={(event) => updateShock(index, { pct: event.target.value })}
                  data-scenarios-shock-field="pct"
                />
              </label>
            )}
            <div className="grid grid-cols-2 gap-2">
              <label>
                <span className="label">{it.scenarios.shockStartYear}</span>
                <input
                  className="field mt-1 h-8 w-full text-right tnum"
                  inputMode="numeric"
                  value={shock.start_year}
                  onChange={(event) => updateShock(index, { start_year: event.target.value })}
                  data-scenarios-shock-field="start_year"
                />
              </label>
              {shockUsesDuration(shock.kind) && (
                <label>
                  <span className="label">{it.scenarios.shockDuration}</span>
                  <input
                    className="field mt-1 h-8 w-full text-right tnum"
                    inputMode="numeric"
                    placeholder={it.scenarios.durationHint}
                    value={shock.duration_years}
                    onChange={(event) =>
                      updateShock(index, { duration_years: event.target.value })
                    }
                    data-scenarios-shock-field="duration_years"
                  />
                </label>
              )}
            </div>
            {shockUsesRecovery(shock.kind) && (
              <div className="grid grid-cols-2 gap-2">
                <label>
                  <span className="label">{it.scenarios.shockRecoveryPct}</span>
                  <input
                    className="field mt-1 h-8 w-full text-right tnum"
                    inputMode="decimal"
                    value={shock.recovery_pct}
                    onChange={(event) =>
                      updateShock(index, { recovery_pct: event.target.value })
                    }
                    data-scenarios-shock-field="recovery_pct"
                  />
                </label>
                <label>
                  <span className="label">{it.scenarios.shockRecoveryYear}</span>
                  <input
                    className="field mt-1 h-8 w-full text-right tnum"
                    inputMode="numeric"
                    value={shock.recovery_year}
                    onChange={(event) =>
                      updateShock(index, { recovery_year: event.target.value })
                    }
                    data-scenarios-shock-field="recovery_year"
                  />
                </label>
              </div>
            )}
            <button
              type="button"
              className="btn h-7 w-fit text-[11px]"
              disabled={form.shocks.length <= 1}
              onClick={() => removeShock(index)}
              data-scenarios-shock-remove={index}
            >
              {it.scenarios.removeShock}
            </button>
          </fieldset>
        ))}
        <button
          type="button"
          className="btn h-8 text-[12px]"
          onClick={addShock}
          data-scenarios-shock-add
        >
          {it.scenarios.addShock}
        </button>
        <p className="text-[11px] text-muted">{it.scenarios.amountHint}</p>
      </div>
      <div className="grid gap-2 border-t border-line pt-3">
        <h3 className="text-[12px] font-560">{it.scenarios.mcParams}</h3>
        <div className="grid grid-cols-2 gap-2">
          <label>
            <span className="label">{it.scenarios.mcScenariosCount}</span>
            <input
              className="field mt-1 h-8 w-full text-right tnum"
              inputMode="numeric"
              placeholder={it.scenarios.mcDefault}
              value={form.mc_scenarios}
              onChange={(event) => update("mc_scenarios", event.target.value)}
              data-scenarios-field="mc_scenarios"
            />
          </label>
          <label>
            <span className="label">{it.scenarios.mcSeedLabel}</span>
            <input
              className="field mt-1 h-8 w-full text-right tnum"
              inputMode="numeric"
              placeholder={it.scenarios.mcDefault}
              value={form.mc_seed}
              onChange={(event) => update("mc_seed", event.target.value)}
              data-scenarios-field="mc_seed"
            />
          </label>
          <label>
            <span className="label">{it.scenarios.mcEquityVol}</span>
            <input
              className="field mt-1 h-8 w-full text-right tnum"
              inputMode="decimal"
              placeholder={it.scenarios.mcDefault}
              value={form.mc_equity_vol}
              onChange={(event) => update("mc_equity_vol", event.target.value)}
              data-scenarios-field="mc_equity_vol"
            />
          </label>
          <label>
            <span className="label">{it.scenarios.mcBondVol}</span>
            <input
              className="field mt-1 h-8 w-full text-right tnum"
              inputMode="decimal"
              placeholder={it.scenarios.mcDefault}
              value={form.mc_bond_vol}
              onChange={(event) => update("mc_bond_vol", event.target.value)}
              data-scenarios-field="mc_bond_vol"
            />
          </label>
        </div>
      </div>
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          className="btn h-8 text-[12px]"
          disabled={busy}
          onClick={onSubmit}
          data-scenarios-simulate
        >
          {busy ? it.scenarios.comparing : it.scenarios.compare}
        </button>
        <button
          type="button"
          className="btn h-8 text-[12px]"
          disabled={saving}
          onClick={onSave}
          data-scenarios-save
        >
          {saving ? it.scenarios.saving : it.scenarios.save}
        </button>
        <button
          type="button"
          className="btn h-8 text-[12px]"
          disabled={!canDelete || saving}
          onClick={onDelete}
          data-scenarios-delete
        >
          {it.scenarios.delete}
        </button>
        <button
          type="button"
          className="btn h-8 text-[12px]"
          disabled={busy || saving}
          onClick={onReset}
          data-scenarios-reset
        >
          {it.scenarios.reset}
        </button>
      </div>
      {saveError && (
        <p role="alert" className="text-[12px] text-neg" data-scenarios-save-error="1">
          {saveError}
        </p>
      )}
    </div>
  );

  const margin = (
    <div
      role="region"
      tabIndex={0}
      className="grid max-h-[calc(100vh-290px)] content-start gap-3 overflow-auto pr-1"
      aria-label={it.scenarios.assumptions}
    >
      <div>
        <h2 className="label">{it.scenarios.assumptions}</h2>
        {data ? (
          <dl className="mt-1 grid gap-1 text-[11px] leading-relaxed text-muted">
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.scenarios.initialCapital}</dt>
              <dd className="tnum text-right">
                <Money value={data.assumptions.initial_capital} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.scenarios.baseIncome}</dt>
              <dd className="tnum text-right">
                <Money value={data.assumptions.base_income} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.scenarios.baseSpending}</dt>
              <dd className="tnum text-right">
                <Money value={data.assumptions.base_spending} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.scenarios.netReturn}</dt>
              <dd className="tnum text-right">
                {data.assumptions.net_return_percent}%
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.scenarios.inflation}</dt>
              <dd className="tnum text-right">
                {data.assumptions.inflation_percent}%
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.scenarios.horizon}</dt>
              <dd className="tnum text-right">{data.assumptions.horizon_years}</dd>
            </div>
          </dl>
        ) : (
          <p className="mt-1 text-[11px] leading-relaxed text-muted">—</p>
        )}
      </div>
      <div>
        <h2 className="label">{it.scenarios.rule}</h2>
        <p className="mt-1 text-[11px] leading-relaxed text-muted" data-scenarios-rule>
          {data?.run_b.rule ?? "—"}
        </p>
      </div>
      {data && data.missing.length > 0 && (
        <div data-scenarios-missing>
          <h2 className="label">{it.scenarios.missing}</h2>
          <ul className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted">
            {data.missing.map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
        </div>
      )}
      <p className="text-[11px] leading-relaxed text-muted" data-scenarios-not-simulation="1">
        {it.scenarios.notSimulation}
      </p>
    </div>
  );

  const content = !ready || (busy && !data) ? (
    <p className="py-6 text-[12px] text-muted" data-scenarios-loading="1">
      {it.scenarios.loading}
    </p>
  ) : error ? (
    <div role="alert" className="grid gap-2 py-6 text-[12px] text-neg">
      <span>{it.scenarios.failed.replace("{message}", error)}</span>
      <button
        type="button"
        className="btn h-7 w-fit text-[11px]"
        onClick={onRetry}
        data-scenarios-retry
      >
        {it.scenarios.retry}
      </button>
    </div>
  ) : data ? (
    <div className="grid gap-5">
      {data.scenarios.length === 0 && (
        <p className="text-[12px] text-muted" data-scenarios-empty-note="1">
          {it.scenarios.noSaved}
        </p>
      )}
      <SummaryBlock data={data} privacy={privacy} />
      <section aria-label={it.scenarios.comparison} className="grid gap-3">
        <h2 className="text-[14px] font-560">{it.scenarios.comparison}</h2>
        <CompareCurves runA={data.run_a} runB={data.run_b} privacy={privacy} />
        <CompareTable runA={data.run_a} runB={data.run_b} privacy={privacy} />
      </section>
      {data.monte_carlo && (
        <section
          aria-label={it.scenarios.monteCarlo}
          className="grid gap-3 border-t border-line pt-4"
          data-scenarios-mc="1"
          data-scenarios-mc-seed={data.monte_carlo.seed}
          data-scenarios-mc-scenarios={data.monte_carlo.scenarios}
        >
          <h2 className="text-[14px] font-560">{it.scenarios.monteCarlo}</h2>
          <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
            <div>
              <dt className="label">{it.scenarios.mcSuccessA}</dt>
              <dd className="tnum mt-0.5">{data.monte_carlo.run_a.success_probability}</dd>
            </div>
            <div>
              <dt className="label">{it.scenarios.mcSuccessB}</dt>
              <dd className="tnum mt-0.5">{data.monte_carlo.run_b.success_probability}</dd>
            </div>
            <div>
              <dt className="label">{it.scenarios.mcDelta}</dt>
              <dd className="tnum mt-0.5">
                <Money value={data.monte_carlo.delta_p50_final_nominal} privacy={privacy} />
              </dd>
            </div>
            <div>
              <dt className="label">{it.scenarios.mcP50A}</dt>
              <dd className="tnum mt-0.5">
                <Money value={data.monte_carlo.run_a.p50_final_nominal} privacy={privacy} />
              </dd>
            </div>
            <div>
              <dt className="label">{it.scenarios.mcP50B}</dt>
              <dd className="tnum mt-0.5">
                <Money value={data.monte_carlo.run_b.p50_final_nominal} privacy={privacy} />
              </dd>
            </div>
            <div>
              <dt className="label">{it.scenarios.mcDepletionAge}</dt>
              <dd className="tnum mt-0.5">
                {data.monte_carlo.run_b.median_depletion_age ?? "—"}
              </dd>
            </div>
          </dl>
          <p className="text-[11px] text-muted">
            {it.scenarios.mcNote.replace("{seed}", String(data.monte_carlo.seed))}
          </p>
        </section>
      )}
      <section aria-label={it.scenarios.resilience} className="grid gap-3 border-t border-line pt-4">
        <h2 className="text-[14px] font-560">{it.scenarios.resilience}</h2>
        <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
          <div>
            <dt className="label">{it.scenarios.firstBelow}</dt>
            <dd
              className="tnum mt-0.5"
              data-scenarios-first-below={data.run_b.totals.first_below_plan_year ?? ""}
            >
              {data.run_b.totals.first_below_plan_year === null
                ? it.scenarios.never
                : it.scenarios.yearN.replace(
                    "{year}",
                    String(data.run_b.totals.first_below_plan_year),
                  )}
            </dd>
          </div>
          <div>
            <dt className="label">{it.scenarios.depletion}</dt>
            <dd
              className="tnum mt-0.5"
              data-scenarios-depletion={data.run_b.totals.depletion_year ?? ""}
            >
              {data.run_b.totals.depletion_year === null
                ? it.scenarios.never
                : it.scenarios.yearN.replace(
                    "{year}",
                    String(data.run_b.totals.depletion_year),
                  )}
            </dd>
          </div>
        </dl>
        {data.run_b.decomposition.length > 0 && (
          <div className="overflow-x-auto">
            <table className="w-full text-[12px]" data-scenarios-decomposition-table="1">
              <caption className="sr-only">{it.scenarios.decomposition}</caption>
              <thead>
                <tr className="border-b border-line text-left text-muted">
                  <th scope="col" className="py-1 pr-2 font-normal">{it.scenarios.shock}</th>
                  <th scope="col" className="py-1 text-right font-normal">{it.scenarios.impact}</th>
                </tr>
              </thead>
              <tbody>
                {data.run_b.decomposition.map((item) => (
                  <tr
                    key={item.shock_id}
                    className="border-b border-line/60 last:border-b-0"
                    data-scenarios-decomposition={item.shock_id}
                    data-scenarios-decomposition-impact-minor={item.impact.minor}
                  >
                    <th scope="row" className="py-1 pr-2 text-left font-normal">
                      {item.label}
                    </th>
                    <td className="tnum py-1 text-right">
                      <span
                        className={
                          item.impact.minor > 0
                            ? "text-pos"
                            : item.impact.minor < 0
                              ? "text-neg"
                              : ""
                        }
                      >
                        {signed(item.impact, privacy)}
                      </span>
                    </td>
                  </tr>
                ))}
                <tr
                  className="border-b-0"
                  data-scenarios-decomposition-interaction={data.run_b.interaction.minor}
                >
                  <th scope="row" className="py-1 pr-2 text-left font-normal">
                    {it.scenarios.interaction}
                  </th>
                  <td className="tnum py-1 text-right">
                    {signed(data.run_b.interaction, privacy)}
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        )}
      </section>
      {data.scenarios.length > 0 && (
        <section aria-label={it.scenarios.savedList} className="grid gap-3 border-t border-line pt-4">
          <h2 className="text-[14px] font-560">{it.scenarios.savedList}</h2>
          <ul className="grid gap-2">
            {data.scenarios.map((item) => (
              <li
                key={item.id}
                className="flex flex-wrap items-baseline gap-x-3 text-[12px]"
                data-scenarios-saved={item.id}
                data-scenarios-saved-name={item.name}
                data-scenarios-saved-shocks={item.shocks.length}
              >
                <span className="font-560">{item.name}</span>
                <span className="text-muted">
                  {item.shocks.length === 1
                    ? it.scenarios.oneShock
                    : it.scenarios.manyShocks.replace("{count}", String(item.shocks.length))}
                </span>
                {item.note && <span className="text-muted">{item.note}</span>}
                <button
                  type="button"
                  className="btn h-7 text-[11px]"
                  disabled={saving}
                  onClick={() => onEditSaved(item.id)}
                  data-scenarios-saved-edit={item.id}
                >
                  {it.scenarios.edit}
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  ) : (
    <p className="py-6 text-[12px] text-muted" data-scenarios-loading="1">
      {it.scenarios.loading}
    </p>
  );

  return (
    <div
      data-scenarios-ready={ready ? "1" : "0"}
      data-scenarios-busy={busy ? "1" : "0"}
      data-scenarios-as-of={data?.as_of ?? asOf}
      data-scenarios-empty={data && data.scenarios.length === 0 ? "1" : "0"}
      data-scenarios-a={data?.run_a.label ?? ""}
      data-scenarios-b={data?.run_b.label ?? ""}
      data-scenarios-final-minor={data ? String(data.run_b.totals.final_capital.minor) : ""}
      data-scenarios-impact-minor={data ? String(data.run_b.totals.impact.minor) : ""}
      data-scenarios-saved-count={String(data?.scenarios.length ?? 0)}
    >
      <Simulatore
        title={it.scenarios.title}
        question={it.scenarios.question}
        period={formatDate(data?.as_of ?? asOf)}
        parameters={parameters}
        onReset={onReset}
        date={formatDate(data?.as_of ?? asOf)}
        rules={data?.run_b.rule ?? "—"}
        margin={margin}
        embedded={!standalone}
      >
        {error && data && (
          <div role="alert" className="grid gap-2 text-[12px] text-neg">
            <span>{it.scenarios.failed.replace("{message}", error)}</span>
            <button
              type="button"
              className="btn h-7 w-fit text-[11px]"
              onClick={onRetry}
              data-scenarios-retry
            >
              {it.scenarios.retry}
            </button>
          </div>
        )}
        {content}
      </Simulatore>
    </div>
  );
}

/**
 * PIA-9 — Scenari «e se…», template T4.
 *
 * Il confronto fra due corse (piano o scenario) arriva da
 * `POST /api/planning/scenarios/compare` (motore deterministico §10.5);
 * l'interfaccia formatta soltanto. Salvataggio e cancellazione usano
 * `POST /api/planning/scenarios` e `/delete`.
 */
export function Scenarios({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = period.end;
  const [form, setForm] = useState<ScenariosForm>(() => scenariosDefaults());
  const [data, setData] = useState<ScenarioCompareDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const autoSelected = useRef(false);

  async function execute(next: ScenariosForm, current: ScenarioCompareDto | null) {
    if (next.b_choice === "custom") {
      const issue = validateBuilder(next);
      if (issue) {
        setData(current);
        setError(issue);
        setReady(true);
        return;
      }
    }
    setBusy(true);
    setError(null);
    try {
      const report = await runScenarioCompare(toCompareRequest(next, asOf, current));
      setData(report);
    } catch (cause) {
      setData(current);
      setError(errorText(cause));
    } finally {
      setBusy(false);
      setReady(true);
    }
  }

  useEffect(() => {
    let cancelled = false;
    async function boot() {
      await execute(scenariosDefaults(), null);
      if (cancelled) return;
    }
    void boot();
    return () => {
      cancelled = true;
    };
    // Il confronto parte una volta con i dati dell'archivio.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // All'avvio B è il piano: appena arriva l'elenco, B diventa il primo
  // scenario salvato (se c'è), così la pagina mostra subito un confronto.
  useEffect(() => {
    if (autoSelected.current || !data || form.b_choice !== "") return;
    if (data.scenarios.length === 0) {
      autoSelected.current = true;
      return;
    }
    autoSelected.current = true;
    const next = { ...form, b_choice: `saved:${data.scenarios[0]?.id ?? ""}` };
    setForm(next);
    void execute(next, data);
    // Una sola selezione automatica.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [data]);

  function handleReset() {
    autoSelected.current = false;
    const next = scenariosDefaults();
    setForm(next);
    void execute(next, data);
  }

  async function handleSave() {
    if (form.name.trim() === "") {
      setSaveError(it.scenarios.invalidName);
      return;
    }
    const issue = validateBuilder(form);
    if (issue) {
      setSaveError(issue);
      return;
    }
    setSaving(true);
    setSaveError(null);
    try {
      const request: ScenarioSaveRequest = {
        id: form.edit_id,
        name: form.name.trim(),
        note: emptyToNull(form.note),
        shocks: form.shocks.map(shockToInput),
      };
      const list = await saveScenario(request);
      const saved = list.scenarios.find((item) => item.name === request.name);
      const next: ScenariosForm = {
        ...form,
        edit_id: saved ? saved.id : form.edit_id,
        b_choice: saved ? `saved:${saved.id}` : form.b_choice,
      };
      setForm(next);
      await execute(next, data);
    } catch (cause) {
      setSaveError(errorText(cause));
    } finally {
      setSaving(false);
    }
  }

  async function handleDelete() {
    const id = form.b_choice.startsWith("saved:")
      ? form.b_choice.slice("saved:".length)
      : form.edit_id;
    if (!id) return;
    setSaving(true);
    setSaveError(null);
    try {
      await deleteScenario({ id });
      const next: ScenariosForm = { ...form, b_choice: "", edit_id: null };
      setForm(next);
      await execute(next, data);
    } catch (cause) {
      setSaveError(errorText(cause));
    } finally {
      setSaving(false);
    }
  }

  function handleEditSaved(id: string) {
    const found = data?.scenarios.find((item) => item.id === id);
    if (!found) return;
    setForm({
      ...form,
      edit_id: found.id,
      name: found.name,
      note: found.note,
      shocks:
        found.shocks.length > 0
          ? found.shocks.map(shockFormFromDto)
          : [shockFormDefaults()],
      b_choice: "custom",
    });
  }

  return (
    <ScenariosView
      data={data}
      form={form}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onFormChange={setForm}
      onSubmit={() => void execute(form, data)}
      onReset={handleReset}
      onSave={() => void handleSave()}
      onDelete={() => void handleDelete()}
      onEditSaved={handleEditSaved}
      onRetry={() => void execute(form, data)}
      saving={saving}
      saveError={saveError}
    />
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function ScenariosPreview({
  data,
  form,
  privacy = false,
  error = null,
}: {
  data: ScenarioCompareDto;
  form?: ScenariosForm;
  privacy?: boolean;
  error?: string | null;
}) {
  return (
    <ScenariosView
      data={data}
      form={form ?? scenariosDefaults()}
      privacy={privacy}
      busy={false}
      ready
      error={error}
      asOf={data.as_of}
      onFormChange={() => {}}
      onSubmit={() => {}}
      onReset={() => {}}
      onSave={() => {}}
      onDelete={() => {}}
      onEditSaved={() => {}}
      standalone
    />
  );
}
