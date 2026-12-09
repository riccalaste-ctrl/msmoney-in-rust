import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type {
  DebtDto,
  DebtInstallmentDto,
  MortgageScenarioDto,
  MortgageSimulatorDto,
  MortgageSimulatorRequest,
} from "../bindings.specta";
import { Simulatore } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { debts, runMortgageSimulator } from "../lib/backend";
import { formatDate, parseLocalizedNumber } from "../lib/format";
import { it } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Parametro vuoto = scenario assente (surroga, tasso variabile) o default del motore (rendimento atteso 4 %). */
export type MortgageSimulatorForm = {
  loan_id: string;
  prepay_amount: string;
  prepay_mode: string;
  subrogation_rate_percent: string;
  subrogation_months: string;
  subrogation_costs: string;
  new_rate_percent: string;
  expected_return_percent: string;
};

/**
 * Default di esempio modificabili (preparazione §2.1): importo da
 * estinguere 20.000 € con durata più corta, surroga al 2,4 % con costi
 * 1.500 €, rendimento atteso 4 %. La durata di surroga vuota è la durata
 * residua; il tasso variabile vuoto disattiva lo scenario.
 */
export function mortgageSimulatorDefaults(): MortgageSimulatorForm {
  return {
    loan_id: "",
    prepay_amount: "20000",
    prepay_mode: "duration",
    subrogation_rate_percent: "2,4",
    subrogation_months: "",
    subrogation_costs: "1500",
    new_rate_percent: "",
    expected_return_percent: "4",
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

function toRequest(form: MortgageSimulatorForm, asOf: string): MortgageSimulatorRequest {
  return {
    as_of: asOf,
    loan_id: emptyToNull(form.loan_id),
    prepay_amount: emptyToNull(form.prepay_amount),
    prepay_mode: emptyToNull(form.prepay_mode),
    subrogation_rate_percent: emptyToNull(form.subrogation_rate_percent),
    subrogation_months: emptyToNullNumber(form.subrogation_months),
    subrogation_costs: emptyToNull(form.subrogation_costs),
    new_rate_percent: emptyToNull(form.new_rate_percent),
    expected_return_percent: emptyToNull(form.expected_return_percent),
  };
}

/**
 * Controllo di forma prima di chiamare il motore: nessun calcolo
 * finanziario, solo messaggi espliciti per i parametri non validi.
 */
function validateForm(form: MortgageSimulatorForm): string | null {
  if (form.prepay_amount.trim() !== "") {
    const amount = parseLocalizedNumber(form.prepay_amount);
    if (amount === null || amount < 0) return it.mortgageSimulator.invalidNumbers;
  }
  if (form.subrogation_rate_percent.trim() !== "") {
    const rate = parseLocalizedNumber(form.subrogation_rate_percent);
    if (rate === null || rate <= 0 || rate > 100) {
      return it.mortgageSimulator.invalidPercents;
    }
  }
  if (form.subrogation_months.trim() !== "") {
    const months = emptyToNullNumber(form.subrogation_months);
    if (months === null || !Number.isInteger(months) || months < 1 || months > 1200) {
      return it.mortgageSimulator.invalidMonths;
    }
  }
  if (form.subrogation_costs.trim() !== "") {
    const costs = parseLocalizedNumber(form.subrogation_costs);
    if (costs === null || costs < 0) return it.mortgageSimulator.invalidNumbers;
  }
  if (form.new_rate_percent.trim() !== "") {
    const rate = parseLocalizedNumber(form.new_rate_percent);
    if (rate === null || rate <= 0 || rate > 100) {
      return it.mortgageSimulator.invalidPercents;
    }
  }
  const expectedReturn = parseLocalizedNumber(form.expected_return_percent);
  if (expectedReturn === null || expectedReturn <= -100 || expectedReturn > 100) {
    return it.mortgageSimulator.invalidPercents;
  }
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

function SelectInput({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: string;
  options: { value: string; label: string }[];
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
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </label>
  );
}

function scenarioLabel(kind: string): string {
  if (kind === "partial") return it.mortgageSimulator.scenarioPartial;
  if (kind === "full") return it.mortgageSimulator.scenarioFull;
  if (kind === "subrogation") return it.mortgageSimulator.scenarioSubrogation;
  if (kind === "rate-reset") return it.mortgageSimulator.scenarioRateReset;
  return it.mortgageSimulator.scenarioBase;
}

function investOutcomeLabel(outcome: string): string {
  if (outcome === "investire") return it.mortgageSimulator.investOutcomeInvest;
  if (outcome === "estinguere") return it.mortgageSimulator.investOutcomeRepay;
  return it.mortgageSimulator.investOutcomeEqual;
}

/** Anni guadagnati da mesi risparmiati, con un decimale (solo formato). */
function yearsText(monthsSaved: number): string {
  if (monthsSaved === 0) return "—";
  return (monthsSaved / 12).toFixed(1).replace(".", ",");
}

/** Riepilogo: il risparmio maggiore fra gli scenari attivi. */
function SummaryBlock({ data, privacy }: { data: MortgageSimulatorDto; privacy: boolean }) {
  const candidates = data.scenarios.filter((item) => item.kind !== "base");
  const best = candidates.reduce<MortgageScenarioDto | null>(
    (current, item) =>
      current === null || item.saving.minor > current.saving.minor ? item : current,
    null,
  );
  return (
    <section
      aria-label={it.mortgageSimulator.summary}
      data-mortgage-simulator-summary="1"
      data-mortgage-simulator-best-kind={best?.kind ?? ""}
      data-mortgage-simulator-best-saving-minor={String(best?.saving.minor ?? "")}
      className="grid gap-2 border-b border-line pb-4"
    >
      <h2 className="text-[14px] font-560">{it.mortgageSimulator.summary}</h2>
      {best === null || best.saving.minor <= 0 ? (
        <p className="text-[12px] text-muted">{it.mortgageSimulator.noSaving}</p>
      ) : (
        <p className="text-[12px]">
          {it.mortgageSimulator.bestSaving
            .replace("{scenario}", scenarioLabel(best.kind))
            .replace("{months}", String(best.months_saved))}
          {": "}
          <span className="tnum">
            <Money value={best.saving} privacy={privacy} />
          </span>
          {best.months_saved > 0 && (
            <span className="text-muted">
              {" · "}
              {it.mortgageSimulator.yearsGained.replace(
                "{years}",
                yearsText(best.months_saved),
              )}
            </span>
          )}
        </p>
      )}
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-4">
        <div>
          <dt className="label">{it.mortgageSimulator.loan}</dt>
          <dd className="mt-0.5">{data.loan_name ?? "—"}</dd>
        </div>
        <div>
          <dt className="label">{it.mortgageSimulator.baseTotal}</dt>
          <dd className="tnum mt-0.5">
            {data.scenarios[0] ? (
              <Money value={data.scenarios[0].total_due} privacy={privacy} />
            ) : (
              "—"
            )}
          </dd>
        </div>
        <div>
          <dt className="label">{it.mortgageSimulator.basePayment}</dt>
          <dd className="tnum mt-0.5">
            {data.scenarios[0] ? (
              <Money value={data.scenarios[0].payment} privacy={privacy} />
            ) : (
              "—"
            )}
          </dd>
        </div>
        <div>
          <dt className="label">{it.mortgageSimulator.baseMonths}</dt>
          <dd className="tnum mt-0.5">{data.scenarios[0]?.months ?? "—"}</dd>
        </div>
      </dl>
    </section>
  );
}

/** Una riga della tabella di confronto fra scenari. */
function ScenarioRow({
  item,
  privacy,
}: {
  item: MortgageScenarioDto;
  privacy: boolean;
}) {
  return (
    <tr
      data-mortgage-scenario={item.kind}
      data-mortgage-scenario-payment-minor={item.payment.minor}
      data-mortgage-scenario-months={item.months}
      data-mortgage-scenario-interest-minor={item.interest_remaining.minor}
      data-mortgage-scenario-total-minor={item.total_due.minor}
      data-mortgage-scenario-saving-minor={item.saving.minor}
      data-mortgage-scenario-months-saved={item.months_saved}
      data-mortgage-scenario-breakeven-month={item.breakeven_month ?? ""}
      data-mortgage-scenario-payment-delta-minor={item.payment_delta.minor}
    >
      <th scope="row" className="whitespace-nowrap text-left font-normal">
        {scenarioLabel(item.kind)}
      </th>
      <td className="tnum text-right text-[12px]">
        <Money value={item.payment} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">{item.months}</td>
      <td className="tnum text-right text-[12px]">
        <Money value={item.interest_remaining} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={item.total_due} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        {item.kind === "base" ? (
          "—"
        ) : (
          <Money value={item.saving} privacy={privacy} />
        )}
      </td>
      <td className="tnum text-right text-[12px]">{yearsText(item.months_saved)}</td>
      <td className="tnum text-right text-[12px]">
        {item.breakeven_month === null ? "—" : item.breakeven_month}
      </td>
    </tr>
  );
}

/** Confronto «estinguere vs investire» sull'importo unico (solo con estinzione parziale). */
function InvestBlock({
  data,
  privacy,
}: {
  data: MortgageSimulatorDto;
  privacy: boolean;
}) {
  const invest = data.invest;
  if (!invest) return null;
  return (
    <section
      aria-label={it.mortgageSimulator.invest}
      data-mortgage-invest="1"
      data-mortgage-invest-outcome={invest.outcome}
      data-mortgage-invest-future-minor={invest.future_value.minor}
      data-mortgage-invest-gain-minor={invest.gain.minor}
      data-mortgage-invest-prepay-saving-minor={invest.prepay_saving.minor}
      className="grid gap-2 border-b border-line pb-4"
    >
      <h2 className="text-[14px] font-560">{it.mortgageSimulator.invest}</h2>
      <p className="text-[12px]">{investOutcomeLabel(invest.outcome)}</p>
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-4">
        <div>
          <dt className="label">{it.mortgageSimulator.investAmount}</dt>
          <dd className="tnum mt-0.5">
            <Money value={invest.amount} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.mortgageSimulator.investFuture}</dt>
          <dd className="tnum mt-0.5">
            <Money value={invest.future_value} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.mortgageSimulator.investGain}</dt>
          <dd className="tnum mt-0.5">
            <Money value={invest.gain} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.mortgageSimulator.investPrepaySaving}</dt>
          <dd className="tnum mt-0.5">
            <Money value={invest.prepay_saving} privacy={privacy} />
          </dd>
        </div>
      </dl>
    </section>
  );
}

/** Una rata del piano residuo (riuso della vista di PAT-6). */
function InstallmentRow({
  row,
  privacy,
}: {
  row: DebtInstallmentDto;
  privacy: boolean;
}) {
  return (
    <tr
      data-mortgage-installment={row.index}
      data-mortgage-installment-balance-minor={row.balance.minor}
      data-mortgage-installment-paid={row.paid ? "1" : "0"}
    >
      <th scope="row" className="tnum whitespace-nowrap text-left font-normal">
        {row.index}
      </th>
      <td className="tnum text-right text-[12px]">{formatDate(row.due_on)}</td>
      <td className="tnum text-right text-[12px]">
        <Money value={row.payment} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={row.interest} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={row.principal} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={row.balance} privacy={privacy} />
      </td>
      <td className="text-right text-[12px]">
        {row.paid
          ? it.mortgageSimulator.paid
          : it.mortgageSimulator.toPay}
      </td>
    </tr>
  );
}

/** Un solo impianto per la schermata e per le storie: cambia solo l'origine dei dati. */
export function MortgageSimulatorView({
  data,
  form,
  loans,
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
  data: MortgageSimulatorDto | null;
  form: MortgageSimulatorForm;
  loans: DebtDto[];
  privacy?: boolean;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onFormChange: (next: MortgageSimulatorForm) => void;
  onSubmit: () => void;
  onReset: () => void;
  onRetry?: () => void;
  standalone?: boolean;
}) {
  function update<K extends keyof MortgageSimulatorForm>(
    key: K,
    value: MortgageSimulatorForm[K],
  ) {
    onFormChange({ ...form, [key]: value });
  }

  const parameters = (
    <div className="grid gap-3">
      {loans.length > 0 && (
        <SelectInput
          label={it.mortgageSimulator.loan}
          value={form.loan_id}
          options={loans.map((loan) => ({ value: loan.id, label: loan.name }))}
          onChange={(value) => update("loan_id", value)}
        />
      )}
      <TextInput
        label={it.mortgageSimulator.prepayAmount}
        value={form.prepay_amount}
        onChange={(value) => update("prepay_amount", value)}
      />
      <SelectInput
        label={it.mortgageSimulator.prepayMode}
        value={form.prepay_mode}
        options={[
          { value: "duration", label: it.mortgageSimulator.modeDuration },
          { value: "payment", label: it.mortgageSimulator.modePayment },
        ]}
        onChange={(value) => update("prepay_mode", value)}
      />
      <TextInput
        label={it.mortgageSimulator.subrogationRate}
        value={form.subrogation_rate_percent}
        onChange={(value) => update("subrogation_rate_percent", value)}
      />
      <TextInput
        label={it.mortgageSimulator.subrogationMonths}
        value={form.subrogation_months}
        placeholder={it.mortgageSimulator.remainingMonths}
        onChange={(value) => update("subrogation_months", value)}
      />
      <TextInput
        label={it.mortgageSimulator.subrogationCosts}
        value={form.subrogation_costs}
        onChange={(value) => update("subrogation_costs", value)}
      />
      <TextInput
        label={it.mortgageSimulator.newRate}
        value={form.new_rate_percent}
        onChange={(value) => update("new_rate_percent", value)}
      />
      <TextInput
        label={it.mortgageSimulator.expectedReturn}
        value={form.expected_return_percent}
        onChange={(value) => update("expected_return_percent", value)}
      />
      <button
        type="button"
        className="btn h-8 text-[12px]"
        disabled={busy}
        onClick={onSubmit}
        data-mortgage-simulator-simulate
      >
        {busy ? it.mortgageSimulator.simulating : it.mortgageSimulator.simulate}
      </button>
    </div>
  );

  const margin = (
    <div
      role="region"
      tabIndex={0}
      className="grid max-h-[calc(100vh-290px)] content-start gap-3 overflow-auto pr-1"
      aria-label={it.mortgageSimulator.assumptions}
    >
      <div>
        <h2 className="label">{it.mortgageSimulator.assumptions}</h2>
        {data ? (
          <dl className="mt-1 grid gap-1 text-[11px] leading-relaxed text-muted">
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.mortgageSimulator.prepayAmount}</dt>
              <dd className="tnum text-right">
                <Money value={data.assumptions.prepay_amount} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.mortgageSimulator.prepayMode}</dt>
              <dd className="tnum text-right">
                {data.assumptions.prepay_mode === "payment"
                  ? it.mortgageSimulator.modePayment
                  : it.mortgageSimulator.modeDuration}
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.mortgageSimulator.subrogationRate}</dt>
              <dd className="tnum text-right">
                {data.assumptions.subrogation_rate_percent ?? "—"}
                {data.assumptions.subrogation_rate_percent !== null && "%"}
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.mortgageSimulator.subrogationMonths}</dt>
              <dd className="tnum text-right">
                {data.assumptions.subrogation_months ?? it.mortgageSimulator.remainingMonths}
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.mortgageSimulator.subrogationCosts}</dt>
              <dd className="tnum text-right">
                <Money value={data.assumptions.subrogation_costs} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.mortgageSimulator.newRate}</dt>
              <dd className="tnum text-right">
                {data.assumptions.new_rate_percent ?? "—"}
                {data.assumptions.new_rate_percent !== null && "%"}
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-3">
              <dt>{it.mortgageSimulator.expectedReturn}</dt>
              <dd className="tnum text-right">
                {data.assumptions.expected_return_percent}%
              </dd>
            </div>
          </dl>
        ) : (
          <p className="mt-1 text-[11px] leading-relaxed text-muted">—</p>
        )}
      </div>
      <div>
        <h2 className="label">{it.mortgageSimulator.rule}</h2>
        <p
          className="mt-1 text-[11px] leading-relaxed text-muted"
          data-mortgage-simulator-rule
        >
          {data?.rule ?? "—"}
        </p>
      </div>
      {data && data.missing.length > 0 && (
        <div data-mortgage-simulator-missing>
          <h2 className="label">{it.mortgageSimulator.missing}</h2>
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
    <p className="py-6 text-[12px] text-muted" data-mortgage-simulator-loading="1">
      {it.mortgageSimulator.loading}
    </p>
  ) : error ? (
    <div role="alert" className="grid gap-2 py-6 text-[12px] text-neg">
      <span>{it.mortgageSimulator.failed.replace("{message}", error)}</span>
      <button
        type="button"
        className="btn h-7 w-fit text-[11px]"
        onClick={onRetry}
        data-mortgage-simulator-retry
      >
        {it.mortgageSimulator.retry}
      </button>
    </div>
  ) : data ? (
    <div className="grid gap-5">
      {data.empty && (
        <p className="text-[12px] text-muted" data-mortgage-simulator-empty-note="1">
          {it.mortgageSimulator.empty}
        </p>
      )}
      {!data.empty && (
        <>
          <SummaryBlock data={data} privacy={privacy} />
          <InvestBlock data={data} privacy={privacy} />
          <section aria-label={it.mortgageSimulator.comparison} className="grid gap-2">
            <h2 className="text-[14px] font-560">{it.mortgageSimulator.comparison}</h2>
            <div
              className="overflow-auto"
              role="region"
              aria-label={it.mortgageSimulator.comparison}
              tabIndex={0}
            >
              <table className="grid" aria-label={it.mortgageSimulator.comparison}>
                <caption className="sr-only">{it.mortgageSimulator.comparison}</caption>
                <thead>
                  <tr>
                    <th className="text-left">{it.mortgageSimulator.scenario}</th>
                    <th className="text-right">{it.mortgageSimulator.payment}</th>
                    <th className="text-right">{it.mortgageSimulator.months}</th>
                    <th className="text-right">{it.mortgageSimulator.interestRemaining}</th>
                    <th className="text-right">{it.mortgageSimulator.totalDue}</th>
                    <th className="text-right">{it.mortgageSimulator.saving}</th>
                    <th className="text-right">{it.mortgageSimulator.yearsGainedCol}</th>
                    <th className="text-right">{it.mortgageSimulator.breakeven}</th>
                  </tr>
                </thead>
                <tbody>
                  {data.scenarios.map((item) => (
                    <ScenarioRow key={item.kind} item={item} privacy={privacy} />
                  ))}
                </tbody>
              </table>
            </div>
          </section>
          <section aria-label={it.mortgageSimulator.schedule} className="grid gap-2">
            <h2 className="text-[14px] font-560">{it.mortgageSimulator.schedule}</h2>
            <div
              className="overflow-auto"
              role="region"
              aria-label={it.mortgageSimulator.schedule}
              tabIndex={0}
            >
              <table className="grid" aria-label={it.mortgageSimulator.schedule}>
                <caption className="sr-only">{it.mortgageSimulator.schedule}</caption>
                <thead>
                  <tr>
                    <th className="text-left">{it.mortgageSimulator.installment}</th>
                    <th className="text-right">{it.mortgageSimulator.dueOn}</th>
                    <th className="text-right">{it.mortgageSimulator.payment}</th>
                    <th className="text-right">{it.mortgageSimulator.interest}</th>
                    <th className="text-right">{it.mortgageSimulator.principal}</th>
                    <th className="text-right">{it.mortgageSimulator.balance}</th>
                    <th className="text-right">{it.mortgageSimulator.state}</th>
                  </tr>
                </thead>
                <tbody>
                  {data.schedule.map((row) => (
                    <InstallmentRow key={row.index} row={row} privacy={privacy} />
                  ))}
                </tbody>
              </table>
            </div>
            {data.truncated && (
              <p className="text-[11px] text-muted">
                {it.mortgageSimulator.truncated.replace(
                  "{count}",
                  String(data.total_installments),
                )}
              </p>
            )}
          </section>
        </>
      )}
    </div>
  ) : (
    <p className="py-6 text-[12px] text-muted" data-mortgage-simulator-loading="1">
      {it.mortgageSimulator.loading}
    </p>
  );

  return (
    <div
      data-mortgage-simulator-ready={ready ? "1" : "0"}
      data-mortgage-simulator-busy={busy ? "1" : "0"}
      data-mortgage-simulator-as-of={data?.as_of ?? asOf}
      data-mortgage-simulator-empty={data?.empty ? "1" : "0"}
      data-mortgage-simulator-loan={data?.loan_name ?? ""}
      data-mortgage-simulator-scenarios={String(data?.scenarios.length ?? 0)}
    >
      <Simulatore
        title={it.mortgageSimulator.title}
        question={it.mortgageSimulator.question}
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
            <span>{it.mortgageSimulator.failed.replace("{message}", error)}</span>
            <button
              type="button"
              className="btn h-7 w-fit text-[11px]"
              onClick={onRetry}
              data-mortgage-simulator-retry
            >
              {it.mortgageSimulator.retry}
            </button>
          </div>
        )}
        {content}
      </Simulatore>
    </div>
  );
}

/**
 * PIA-7 — Mutui e debiti: simulatore, template T4.
 *
 * Il confronto fra scenari, il confronto «estinguere vs investire» e il
 * piano residuo arrivano da `POST /api/planning/mortgage-simulator`
 * (motore deterministico §10.3); l'interfaccia formatta soltanto. La
 * lista dei debiti per il selettore arriva da `POST /api/debts` (PAT-6).
 */
export function MortgageSimulator({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = period.end;
  const [form, setForm] = useState<MortgageSimulatorForm>(() =>
    mortgageSimulatorDefaults(),
  );
  const [loans, setLoans] = useState<DebtDto[]>([]);
  const [data, setData] = useState<MortgageSimulatorDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function execute(next: MortgageSimulatorForm) {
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
      const report = await runMortgageSimulator(toRequest(next, asOf));
      setData(report);
      if (report.loan_id) {
        setForm((current) => ({ ...current, loan_id: report.loan_id ?? "" }));
      }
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
      let next = mortgageSimulatorDefaults();
      try {
        const report = await debts({ as_of: asOf });
        if (cancelled) return;
        setLoans(report.debts);
        const first = report.debts[0];
        if (first) next = { ...next, loan_id: first.id };
      } catch {
        // Senza lista dei debiti il selettore resta vuoto: il motore
        // parte comunque dal primo debito dell'archivio.
      }
      if (cancelled) return;
      setForm(next);
      await execute(next);
    }
    void boot();
    return () => {
      cancelled = true;
    };
    // Il confronto parte una volta con i dati dell'archivio.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function handleReset() {
    const next = mortgageSimulatorDefaults();
    const first = loans[0];
    if (first) next.loan_id = first.id;
    setForm(next);
    void execute(next);
  }

  return (
    <MortgageSimulatorView
      data={data}
      form={form}
      loans={loans}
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
export function MortgageSimulatorPreview({
  data,
  form,
  loans = [],
  privacy = false,
  error = null,
}: {
  data: MortgageSimulatorDto;
  form: MortgageSimulatorForm;
  loans?: DebtDto[];
  privacy?: boolean;
  /** Solo per i test statici: mostra lo stato d'errore con Riprova. */
  error?: string | null;
}) {
  return (
    <MortgageSimulatorView
      data={data}
      form={form}
      loans={loans}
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
