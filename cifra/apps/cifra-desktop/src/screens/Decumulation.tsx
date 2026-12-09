import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type {
  DecumulationDto,
  DecumulationRequest,
  DecumulationYearDto,
  DemoBundle,
  FireMonteCarloRequest,
} from "../bindings.specta";
import { Simulatore } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { loadFireConfig, runDecumulation } from "../lib/backend";
import { formatDate, formatPercent, parseLocalizedNumber } from "../lib/format";
import { it } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function majorText(minor: number): string {
  return (minor / 100).toFixed(2).replace(".", ",");
}

/** Parametro vuoto = valore dal vault (comparti, pensione, età). */
export type DecumulationForm = {
  liquid: string;
  invested: string;
  pension: string;
  annual_expenses: string;
  pension_monthly: string;
  pension_start_year: string;
  net_return_percent: string;
  inflation_percent: string;
  horizon_years: number;
  guard_high_percent: string;
  guard_low_percent: string;
  cut_percent: string;
  boost_percent: string;
  order: [string, string, string];
  annuity_rate_percent: string;
  current_age: string;
};

/**
 * Default dal vault: liquidità e investimenti dallo stato patrimoniale,
 * spesa annua dalla pianificazione. Previdenza e pensione restano vuote:
 * il motore le precompila (TFR corrente e `fire_config`).
 */
export function decumulationDefaults(bundle: DemoBundle): DecumulationForm {
  return {
    liquid: majorText(Math.max(0, bundle.wealth.net_worth.liquid.minor)),
    invested: majorText(Math.max(0, bundle.wealth.net_worth.invested.minor)),
    pension: "",
    annual_expenses: majorText(
      Math.max(0, bundle.planning.annual_expenses.minor),
    ),
    pension_monthly: "",
    pension_start_year: "",
    net_return_percent: "4",
    inflation_percent: "2",
    horizon_years: 30,
    guard_high_percent: "6",
    guard_low_percent: "3",
    cut_percent: "10",
    boost_percent: "10",
    order: ["liquid", "invested", "pension"],
    annuity_rate_percent: "",
    current_age: "",
  };
}

/** La configurazione FIRE salvata precompila pensione mensile, anno di inizio (età pensione − età corrente, minimo 1) ed età oggi. */
function withFireConfig(
  form: DecumulationForm,
  config: FireMonteCarloRequest | null,
): DecumulationForm {
  if (!config) return form;
  return {
    ...form,
    pension_monthly: config.pension_monthly,
    pension_start_year: String(
      Math.max(1, config.pension_age - config.current_age),
    ),
    current_age: String(config.current_age),
  };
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

function toRequest(form: DecumulationForm, asOf: string): DecumulationRequest {
  return {
    as_of: asOf,
    liquid: emptyToNull(form.liquid),
    invested: emptyToNull(form.invested),
    pension: emptyToNull(form.pension),
    annual_expenses: form.annual_expenses,
    pension_monthly: emptyToNull(form.pension_monthly),
    pension_start_year: emptyToNullNumber(form.pension_start_year),
    net_return_percent: form.net_return_percent,
    inflation_percent: form.inflation_percent,
    horizon_years: form.horizon_years,
    guard_high_percent: form.guard_high_percent,
    guard_low_percent: form.guard_low_percent,
    cut_percent: form.cut_percent,
    boost_percent: form.boost_percent,
    order: [...form.order],
    annuity_rate_percent: emptyToNull(form.annuity_rate_percent),
    current_age: emptyToNullNumber(form.current_age),
  };
}

/**
 * Controllo di forma prima di chiamare il motore: nessun calcolo
 * finanziario, solo messaggi espliciti per i parametri non validi.
 */
function validateForm(form: DecumulationForm): string | null {
  const expenses = parseLocalizedNumber(form.annual_expenses);
  if (expenses === null || expenses <= 0) return it.decumulation.invalidExpenses;
  for (const text of [form.liquid, form.invested, form.pension]) {
    if (text.trim() === "") continue;
    const value = parseLocalizedNumber(text);
    if (value === null || value < 0) return it.decumulation.invalidNumbers;
  }
  const pensionMonthly = parseLocalizedNumber(form.pension_monthly);
  if (
    form.pension_monthly.trim() !== "" &&
    (pensionMonthly === null || pensionMonthly < 0)
  ) {
    return it.decumulation.invalidNumbers;
  }
  if (form.pension_start_year.trim() !== "") {
    const start = emptyToNullNumber(form.pension_start_year);
    if (start === null || start < 1) return it.decumulation.invalidNumbers;
  }
  const netReturn = parseLocalizedNumber(form.net_return_percent);
  if (netReturn === null || netReturn <= -100 || netReturn > 100) {
    return it.decumulation.invalidPercents;
  }
  const inflation = parseLocalizedNumber(form.inflation_percent);
  if (inflation === null || inflation <= -100) {
    return it.decumulation.invalidPercents;
  }
  if (
    !Number.isInteger(form.horizon_years) ||
    form.horizon_years < 1 ||
    form.horizon_years > 100
  ) {
    return it.decumulation.invalidHorizon;
  }
  const guardHigh = parseLocalizedNumber(form.guard_high_percent);
  const guardLow = parseLocalizedNumber(form.guard_low_percent);
  if (
    guardHigh === null ||
    guardLow === null ||
    guardHigh < 0 ||
    guardHigh > 100 ||
    guardLow < 0 ||
    guardLow > 100 ||
    guardHigh <= guardLow
  ) {
    return it.decumulation.invalidGuards;
  }
  for (const text of [form.cut_percent, form.boost_percent]) {
    const value = parseLocalizedNumber(text);
    if (value === null || value < 0 || value > 100) {
      return it.decumulation.invalidPercents;
    }
  }
  if (form.annuity_rate_percent.trim() !== "") {
    const rate = parseLocalizedNumber(form.annuity_rate_percent);
    if (rate === null || rate < 0 || rate > 100) {
      return it.decumulation.invalidPercents;
    }
  }
  if (form.current_age.trim() !== "") {
    const age = emptyToNullNumber(form.current_age);
    if (age === null || age < 1 || age > 110) return it.decumulation.invalidNumbers;
  }
  if (new Set(form.order).size !== 3) return it.decumulation.orderDuplicate;
  return null;
}

function TextInput({
  label,
  value,
  onChange,
  placeholder,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
}) {
  return (
    <label>
      <span className="label">{label}</span>
      <input
        className="field mt-1 h-8 text-right"
        inputMode="decimal"
        value={value}
        placeholder={placeholder}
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

function OrderSelect({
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
      <select
        className="field mt-1 h-8"
        value={value}
        onChange={(event) => onChange(event.target.value)}
      >
        <option value="liquid">{it.decumulation.orderLiquid}</option>
        <option value="invested">{it.decumulation.orderInvested}</option>
        <option value="pension">{it.decumulation.orderPension}</option>
      </select>
    </label>
  );
}

/** Percentuale grezza del motore (frazione) in percento; assente se base zero. */
function percentText(percent: string | null): string {
  if (percent === null) return "—";
  const value = Number(percent);
  if (!Number.isFinite(value)) return "—";
  const text = formatPercent(value, undefined, 2);
  return value > 0 ? `+${text}` : text;
}

function guardrailLabel(guardrail: string): string {
  if (guardrail === "alto") return it.decumulation.guardHighLabel;
  if (guardrail === "basso") return it.decumulation.guardLowLabel;
  return it.decumulation.guardNoneLabel;
}

function orderLabel(bucket: string): string {
  if (bucket === "liquid") return it.decumulation.orderLiquid;
  if (bucket === "invested") return it.decumulation.orderInvested;
  return it.decumulation.orderPension;
}

/** Curva del capitale di fine anno; in Modalità privacy non si disegna. */
function CapitalCurve({
  years,
  depletionYear,
  privacy,
}: {
  years: DecumulationYearDto[];
  depletionYear: number | null;
  privacy: boolean;
}) {
  if (privacy) {
    return (
      <p className="text-[12px] text-muted" data-decumulation-curve-hidden="1">
        {it.decumulation.curveHiddenPrivacy}
      </p>
    );
  }
  if (years.length === 0) return null;
  const width = 600;
  const height = 180;
  const pad = 8;
  const max = Math.max(...years.map((year) => year.end.minor), 1);
  const points = years
    .map((year, index) => {
      const x =
        years.length === 1
          ? width / 2
          : pad + (index * (width - pad * 2)) / (years.length - 1);
      const y = height - pad - (year.end.minor / max) * (height - pad * 2);
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(" ");
  const depletionX =
    depletionYear === null || years.length === 1
      ? null
      : pad +
        ((depletionYear - 1) * (width - pad * 2)) / (years.length - 1);
  return (
    <div
      role="img"
      aria-label={it.decumulation.curve}
      data-decumulation-curve="1"
      data-decumulation-curve-max-minor={String(max)}
    >
      <svg
        viewBox={`0 0 ${width} ${height}`}
        className="h-44 w-full"
        aria-hidden="true"
      >
        <line
          x1={pad}
          y1={height - pad}
          x2={width - pad}
          y2={height - pad}
          stroke="currentColor"
          strokeOpacity={0.2}
        />
        {depletionX !== null && (
          <line
            x1={depletionX}
            y1={pad}
            x2={depletionX}
            y2={height - pad}
            stroke="currentColor"
            strokeDasharray="4 3"
            strokeOpacity={0.5}
          />
        )}
        <polyline
          points={points}
          fill="none"
          stroke="currentColor"
          strokeWidth={2}
        />
      </svg>
      <p className="mt-1 flex justify-between text-[11px] text-muted">
        <span>
          {it.decumulation.year} 1 ·{" "}
          <Money value={years[0]?.start ?? { minor: 0, currency: "EUR", text: "0,00 €" }} privacy={privacy} />
        </span>
        <span>
          {it.decumulation.year} {years.length} ·{" "}
          <Money
            value={
              years[years.length - 1]?.end ?? {
                minor: 0,
                currency: "EUR",
                text: "0,00 €",
              }
            }
            privacy={privacy}
          />
        </span>
      </p>
    </div>
  );
}

/** Riepilogo del piano: capitale finale (o esaurimento) e totali. */
function SummaryBlock({ data, privacy }: { data: DecumulationDto; privacy: boolean }) {
  const depletion = data.totals.depletion_year;
  return (
    <section
      aria-label={it.decumulation.summary}
      data-decumulation-summary="1"
      data-decumulation-final-minor={String(data.totals.final_capital.minor)}
      data-decumulation-depletion-year={depletion ?? ""}
      className="grid gap-2 border-b border-line pb-4"
    >
      <h2 className="text-[14px] font-560">{it.decumulation.summary}</h2>
      {depletion !== null ? (
        <p className="text-[12px] text-neg" data-decumulation-depletion-note="1">
          {it.decumulation.depletionAt.replace("{year}", String(depletion))}
        </p>
      ) : (
        <p className="text-[12px] text-muted">{it.decumulation.noDepletion}</p>
      )}
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-4">
        <div>
          <dt className="label">{it.decumulation.finalCapital}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.final_capital} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.decumulation.effectiveSpending}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.effective_spending_total} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.decumulation.pensionTotal}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.pension_total} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.decumulation.withdrawalTotal}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.withdrawal_total} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.decumulation.returnTotal}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.return_total} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.decumulation.averageWithdrawal}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.average_withdrawal} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.decumulation.guardHighYears}</dt>
          <dd className="tnum mt-0.5">{data.totals.guard_high_years}</dd>
        </div>
        <div>
          <dt className="label">{it.decumulation.guardLowYears}</dt>
          <dd className="tnum mt-0.5">{data.totals.guard_low_years}</dd>
        </div>
      </dl>
    </section>
  );
}

/** Una riga del piano: un anno, con tutti i valori intermedi del motore. */
function YearRow({ year, privacy }: { year: DecumulationYearDto; privacy: boolean }) {
  return (
    <tr
      data-decumulation-year={year.year}
      data-decumulation-year-age={year.age ?? ""}
      data-decumulation-year-start-minor={year.start.minor}
      data-decumulation-year-end-minor={year.end.minor}
      data-decumulation-year-withdrawal-minor={year.withdrawal.minor}
      data-decumulation-year-shortfall-minor={year.shortfall.minor}
      data-decumulation-year-guardrail={year.guardrail}
    >
      <th scope="row" className="tnum whitespace-nowrap text-left font-normal">
        {year.year}
      </th>
      <td className="tnum text-right text-[12px]">{year.age ?? "—"}</td>
      <td className="tnum text-right text-[12px]">
        <Money value={year.start} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={year.target_spending} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        {guardrailLabel(year.guardrail)}
        {year.withdrawal_rate !== null && (
          <span className="text-muted"> · {percentText(year.withdrawal_rate)}</span>
        )}
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={year.effective_spending} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={year.pension} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={year.need} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={year.total_return} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={year.withdrawal} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={year.end} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        {year.shortfall.minor > 0 ? (
          <span className="text-neg">
            <Money value={year.shortfall} privacy={privacy} />
          </span>
        ) : (
          "—"
        )}
      </td>
    </tr>
  );
}

/** Confronto rendita vs capitale sullo stesso orizzonte (solo con tasso). */
function AnnuityBlock({ data, privacy }: { data: DecumulationDto; privacy: boolean }) {
  const annuity = data.annuity;
  if (!annuity) return null;
  return (
    <section
      aria-label={it.decumulation.annuity}
      data-decumulation-annuity="1"
      data-decumulation-annuity-annual-minor={annuity.annual_annuity.minor}
      data-decumulation-annuity-years={annuity.years_covered}
      className="grid gap-2 border-b border-line pb-4"
    >
      <h2 className="text-[14px] font-560">{it.decumulation.annuity}</h2>
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
        <div>
          <dt className="label">{it.decumulation.annuityAnnual}</dt>
          <dd className="tnum mt-0.5">
            <Money value={annuity.annual_annuity} privacy={privacy} />
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">
            {percentText(annuity.rate)}
          </dd>
        </div>
        <div>
          <dt className="label">{it.decumulation.annuityAverageWithdrawal}</dt>
          <dd className="tnum mt-0.5">
            <Money value={annuity.average_withdrawal} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.decumulation.annuityAverageSpending}</dt>
          <dd className="tnum mt-0.5">
            <Money value={annuity.average_effective_spending} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.decumulation.annuityFinalCapital}</dt>
          <dd className="tnum mt-0.5">
            <Money value={annuity.final_capital} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.decumulation.annuityYearsCovered}</dt>
          <dd className="tnum mt-0.5">
            {annuity.years_covered} / {data.years.length} {it.decumulation.years}
          </dd>
        </div>
      </dl>
    </section>
  );
}

/** Un solo impianto per la schermata e per le storie: cambia solo l'origine dei dati. */
export function DecumulationView({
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
  onRetry = () => {},
  standalone = false,
}: {
  data: DecumulationDto | null;
  form: DecumulationForm;
  privacy?: boolean;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onFormChange: (next: DecumulationForm) => void;
  onSubmit: () => void;
  onReset: () => void;
  onRetry?: () => void;
  standalone?: boolean;
}) {
  function update<K extends keyof DecumulationForm>(
    key: K,
    value: DecumulationForm[K],
  ) {
    onFormChange({ ...form, [key]: value });
  }

  function updateOrder(index: 0 | 1 | 2, value: string) {
    const next: [string, string, string] = [...form.order];
    next[index] = value;
    onFormChange({ ...form, order: next });
  }

  const parameters = (
    <div className="grid gap-3">
      <TextInput
        label={it.decumulation.liquid}
        value={form.liquid}
        placeholder={it.decumulation.fromVault}
        onChange={(value) => update("liquid", value)}
      />
      <TextInput
        label={it.decumulation.invested}
        value={form.invested}
        placeholder={it.decumulation.fromVault}
        onChange={(value) => update("invested", value)}
      />
      <TextInput
        label={it.decumulation.pensionBucket}
        value={form.pension}
        placeholder={it.decumulation.fromVault}
        onChange={(value) => update("pension", value)}
      />
      <TextInput
        label={it.decumulation.annualExpenses}
        value={form.annual_expenses}
        onChange={(value) => update("annual_expenses", value)}
      />
      <TextInput
        label={it.decumulation.pensionMonthly}
        value={form.pension_monthly}
        placeholder={it.decumulation.fromVault}
        onChange={(value) => update("pension_monthly", value)}
      />
      <TextInput
        label={it.decumulation.pensionStartYear}
        value={form.pension_start_year}
        placeholder={it.decumulation.fromVault}
        onChange={(value) => update("pension_start_year", value)}
      />
      <TextInput
        label={it.decumulation.netReturn}
        value={form.net_return_percent}
        onChange={(value) => update("net_return_percent", value)}
      />
      <TextInput
        label={it.decumulation.inflation}
        value={form.inflation_percent}
        onChange={(value) => update("inflation_percent", value)}
      />
      <NumberInput
        label={it.decumulation.horizon}
        value={form.horizon_years}
        onChange={(value) => update("horizon_years", value)}
      />
      <TextInput
        label={it.decumulation.guardHigh}
        value={form.guard_high_percent}
        onChange={(value) => update("guard_high_percent", value)}
      />
      <TextInput
        label={it.decumulation.guardLow}
        value={form.guard_low_percent}
        onChange={(value) => update("guard_low_percent", value)}
      />
      <TextInput
        label={it.decumulation.cut}
        value={form.cut_percent}
        onChange={(value) => update("cut_percent", value)}
      />
      <TextInput
        label={it.decumulation.boost}
        value={form.boost_percent}
        onChange={(value) => update("boost_percent", value)}
      />
      <OrderSelect
        label={it.decumulation.orderFirst}
        value={form.order[0]}
        onChange={(value) => updateOrder(0, value)}
      />
      <OrderSelect
        label={it.decumulation.orderSecond}
        value={form.order[1]}
        onChange={(value) => updateOrder(1, value)}
      />
      <OrderSelect
        label={it.decumulation.orderThird}
        value={form.order[2]}
        onChange={(value) => updateOrder(2, value)}
      />
      <TextInput
        label={it.decumulation.annuityRate}
        value={form.annuity_rate_percent}
        onChange={(value) => update("annuity_rate_percent", value)}
      />
      <TextInput
        label={it.decumulation.currentAge}
        value={form.current_age}
        placeholder={it.decumulation.fromVault}
        onChange={(value) => update("current_age", value)}
      />
      <button
        type="button"
        className="btn h-8 text-[12px]"
        disabled={busy}
        onClick={onSubmit}
        data-decumulation-simulate
      >
        {busy ? it.decumulation.simulating : it.decumulation.simulate}
      </button>
    </div>
  );

  const margin = (
    <div
      role="region"
      tabIndex={0}
      className="grid max-h-[calc(100vh-290px)] content-start gap-3 overflow-auto pr-1"
      aria-label={it.decumulation.assumptions}
    >
      <div>
        <h2 className="label">{it.decumulation.assumptions}</h2>
        {data ? (
          <dl className="mt-1 grid gap-1 text-[11px] leading-relaxed text-muted">
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.decumulation.liquid}</dt>
              <dd className="tnum text-right">
                <Money value={data.assumptions.liquid} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.decumulation.invested}</dt>
              <dd className="tnum text-right">
                <Money value={data.assumptions.invested} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.decumulation.pensionBucket}</dt>
              <dd className="tnum text-right">
                <Money value={data.assumptions.pension} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.decumulation.annualExpenses}</dt>
              <dd className="tnum text-right">
                <Money value={data.assumptions.annual_expenses} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.decumulation.pensionMonthly}</dt>
              <dd className="tnum text-right">
                <Money value={data.assumptions.pension_monthly} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.decumulation.pensionStartYear}</dt>
              <dd className="tnum text-right">
                {data.assumptions.pension_start_year ?? "—"}
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.decumulation.netReturn}</dt>
              <dd className="tnum text-right">
                {data.assumptions.net_return_percent}%
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.decumulation.inflation}</dt>
              <dd className="tnum text-right">
                {data.assumptions.inflation_percent}%
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.decumulation.horizon}</dt>
              <dd className="tnum text-right">
                {data.assumptions.horizon_years} {it.decumulation.years}
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.decumulation.order}</dt>
              <dd className="tnum text-right">
                {data.assumptions.order.map(orderLabel).join(" → ")}
              </dd>
            </div>
          </dl>
        ) : (
          <p className="mt-1 text-[11px] leading-relaxed text-muted">—</p>
        )}
      </div>
      <div>
        <h2 className="label">{it.decumulation.rule}</h2>
        <p className="mt-1 text-[11px] leading-relaxed text-muted" data-decumulation-rule>
          {data?.rule ?? "—"}
        </p>
      </div>
      {data && data.missing.length > 0 && (
        <div data-decumulation-missing>
          <h2 className="label">{it.decumulation.missing}</h2>
          <ul className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted">
            {data.missing.map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );

  const content = !ready || (busy && !data) ? (
    <p className="py-6 text-[12px] text-muted" data-decumulation-loading="1">
      {it.decumulation.loading}
    </p>
  ) : error ? (
    <div role="alert" className="grid gap-2 py-6 text-[12px] text-neg">
      <span>{it.decumulation.failed.replace("{message}", error)}</span>
      <button
        type="button"
        className="btn h-7 w-fit text-[11px]"
        onClick={onRetry}
        data-decumulation-retry
      >
        {it.decumulation.retry}
      </button>
    </div>
  ) : data ? (
    <div className="grid gap-5">
      {data.empty && (
        <p className="text-[12px] text-muted" data-decumulation-empty-note="1">
          {it.decumulation.empty}
        </p>
      )}
      <SummaryBlock data={data} privacy={privacy} />
      <AnnuityBlock data={data} privacy={privacy} />
      <section aria-label={it.decumulation.curve} className="grid gap-2">
        <h2 className="text-[14px] font-560">{it.decumulation.curve}</h2>
        <CapitalCurve
          years={data.years}
          depletionYear={data.totals.depletion_year}
          privacy={privacy}
        />
      </section>
      <section aria-label={it.decumulation.tab} className="grid gap-2">
        <h2 className="text-[14px] font-560">{it.decumulation.tab}</h2>
        <div
          className="overflow-auto"
          role="region"
          aria-label={it.decumulation.tab}
          tabIndex={0}
        >
          <table className="grid" aria-label={it.decumulation.tab}>
            <caption className="sr-only">{it.decumulation.tab}</caption>
            <thead>
              <tr>
                <th className="text-left">{it.decumulation.year}</th>
                <th className="text-right">{it.decumulation.age}</th>
                <th className="text-right">{it.decumulation.start}</th>
                <th className="text-right">{it.decumulation.targetSpending}</th>
                <th className="text-right">{it.decumulation.guardrail}</th>
                <th className="text-right">{it.decumulation.effectiveSpendingCol}</th>
                <th className="text-right">{it.decumulation.pensionCol}</th>
                <th className="text-right">{it.decumulation.need}</th>
                <th className="text-right">{it.decumulation.totalReturn}</th>
                <th className="text-right">{it.decumulation.withdrawal}</th>
                <th className="text-right">{it.decumulation.end}</th>
                <th className="text-right">{it.decumulation.shortfall}</th>
              </tr>
            </thead>
            <tbody>
              {data.years.map((year) => (
                <YearRow key={year.year} year={year} privacy={privacy} />
              ))}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  ) : (
    <p className="py-6 text-[12px] text-muted" data-decumulation-loading="1">
      {it.decumulation.loading}
    </p>
  );

  return (
    <div
      data-decumulation-ready={ready ? "1" : "0"}
      data-decumulation-busy={busy ? "1" : "0"}
      data-decumulation-as-of={data?.as_of ?? asOf}
      data-decumulation-empty={data?.empty ? "1" : "0"}
      data-decumulation-years={String(data?.years.length ?? 0)}
      data-decumulation-final-minor={String(data?.totals.final_capital.minor ?? "")}
      data-decumulation-depletion-year={String(data?.totals.depletion_year ?? "")}
    >
      <Simulatore
        title={it.decumulation.title}
        question={it.decumulation.question}
        period={formatDate(data?.as_of ?? asOf)}
        parameters={parameters}
        onReset={onReset}
        date={formatDate(data?.as_of ?? asOf)}
        rules={data?.rule ?? "—"}
        margin={margin}
        embedded={!standalone}
      >
        {error && data && (
          <div role="alert" className="grid gap-2 text-[12px] text-neg">
            <span>{it.decumulation.failed.replace("{message}", error)}</span>
            <button
              type="button"
              className="btn h-7 w-fit text-[11px]"
              onClick={onRetry}
              data-decumulation-retry
            >
              {it.decumulation.retry}
            </button>
          </div>
        )}
        {content}
      </Simulatore>
    </div>
  );
}

/**
 * PIA-6 — Decumulo e pensione, template T4.
 *
 * Il piano anno per anno, i totali, il confronto rendita vs capitale e la
 * regola arrivano da `POST /api/planning/decumulation` (motore
 * deterministico con soglie di guardia); l'interfaccia formatta soltanto.
 * I comparti vuoti e la pensione assente sono precompilati dal motore
 * (TFR corrente e `fire_config`); la colonna dell'età usa l'età corrente
 * della configurazione FIRE quando presente.
 */
export function Decumulation({ bundle, period, privacy }: ScreenProps) {
  const asOf = period.end;
  const [form, setForm] = useState<DecumulationForm>(() => decumulationDefaults(bundle));
  const [fireConfig, setFireConfig] = useState<FireMonteCarloRequest | null>(null);
  const [data, setData] = useState<DecumulationDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function execute(next: DecumulationForm) {
    const issue = validateForm(next);
    if (issue) {
      setData(null);
      setError(issue);
      setReady(true);
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const plan = await runDecumulation(toRequest(next, asOf));
      setData(plan);
      // I comparti effettivi usati dal motore diventano visibili nel form.
      setForm((current) => ({
        ...current,
        liquid: majorText(plan.assumptions.liquid.minor),
        invested: majorText(plan.assumptions.invested.minor),
        pension: majorText(plan.assumptions.pension.minor),
      }));
    } catch (cause) {
      setData(null);
      setError(errorText(cause));
    } finally {
      setBusy(false);
      setReady(true);
    }
  }

  useEffect(() => {
    let cancelled = false;
    async function boot() {
      let next = decumulationDefaults(bundle);
      try {
        const saved = await loadFireConfig();
        if (saved) {
          setFireConfig(saved);
          next = withFireConfig(next, saved);
        }
      } catch {
        // Nessuna configurazione FIRE salvata: pensione vuota, dal vault.
      }
      if (cancelled) return;
      setForm(next);
      await execute(next);
    }
    void boot();
    return () => {
      cancelled = true;
    };
    // Il piano parte una volta con i dati dell'archivio.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function handleReset() {
    const next = withFireConfig(decumulationDefaults(bundle), fireConfig);
    setForm(next);
    void execute(next);
  }

  return (
    <DecumulationView
      data={data}
      form={form}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onFormChange={setForm}
      onSubmit={() => void execute(form)}
      onReset={handleReset}
      onRetry={() => void execute(form)}
    />
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function DecumulationPreview({
  data,
  form,
  privacy = false,
  error = null,
}: {
  data: DecumulationDto;
  form: DecumulationForm;
  privacy?: boolean;
  /** Solo per i test statici: mostra lo stato d'errore con Riprova. */
  error?: string | null;
}) {
  return (
    <DecumulationView
      data={data}
      form={form}
      privacy={privacy}
      busy={false}
      ready
      error={error}
      asOf={data.as_of}
      onFormChange={() => undefined}
      onSubmit={() => undefined}
      onReset={() => undefined}
      onRetry={() => undefined}
      standalone
    />
  );
}
