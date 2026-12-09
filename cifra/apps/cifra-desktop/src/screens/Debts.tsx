import { useEffect, useState, type ReactNode } from "react";

import type { ScreenProps } from "../App";
import type { DebtDto, DebtInstallmentDto, DebtsDto } from "../bindings.specta";
import { Scheda } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { debts } from "../lib/backend";
import { formatDate, formatPercentText } from "../lib/format";
import { it, tr } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function installmentsLabel(count: number): string {
  return it.debts.installments.replace("{n}", String(count));
}

function rateLabel(rate: string): string {
  return formatPercentText(rate, undefined, 2);
}

/** Riga del registro dei debiti, con i valori del motore negli attributi. */
function DebtRow({ debt, privacy }: { debt: DebtDto; privacy: boolean }) {
  return (
    <tr
      data-debt-row={debt.id}
      data-debt-outstanding={debt.outstanding.minor}
      data-debt-paid={debt.paid_installments}
      data-debt-payment={debt.payment.minor}
    >
      <th
        scope="row"
        className="text-left font-normal"
        style={{ textTransform: "none", letterSpacing: "normal" }}
      >
        <span className="block text-[13px]">{debt.name}</span>
        <span className="text-[11px] text-muted">
          {tr(debt.kind_label)} · {rateLabel(debt.rate)}
        </span>
      </th>
      <td className="tnum text-right text-[12px]">
        <Money value={debt.outstanding} privacy={privacy} />
      </td>
      <td className="tnum whitespace-nowrap text-right text-[12px]">
        <Money value={debt.payment} privacy={privacy} />
      </td>
      <td className="tnum whitespace-nowrap text-right text-[12px]">
        {debt.paid_installments}/{debt.months}
      </td>
      <td className="whitespace-nowrap text-[12px]">
        {debt.closed ? it.debts.closed : it.debts.open}
      </td>
    </tr>
  );
}

function OverviewTab({ data, privacy }: { data: DebtsDto; privacy: boolean }) {
  return (
    <div className="space-y-5" data-debt-overview>
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-4">
        <div>
          <dt className="label">{it.debts.openCount}</dt>
          <dd className="tnum mt-0.5">{data.open_count}</dd>
        </div>
        <div>
          <dt className="label">{it.debts.closedCount}</dt>
          <dd className="tnum mt-0.5">{data.closed_count}</dd>
        </div>
        <div>
          <dt className="label">{it.debts.totalMonthly}</dt>
          <dd className="mt-0.5">
            <Money value={data.total_monthly} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.debts.totalInterestRemaining}</dt>
          <dd className="mt-0.5">
            <Money value={data.total_interest_remaining} privacy={privacy} />
          </dd>
        </div>
      </dl>

      <div className="overflow-auto" role="region" aria-label={it.debts.table} tabIndex={0}>
        <table className="grid" aria-label={it.debts.table}>
          <caption className="sr-only">{it.debts.table}</caption>
          <thead>
            <tr>
              <th className="text-left">{it.debts.debt}</th>
              <th className="text-right">{it.debts.outstanding}</th>
              <th className="text-right">{it.debts.payment}</th>
              <th className="text-right">{it.debts.paid}</th>
              <th className="text-left">{it.debts.status}</th>
            </tr>
          </thead>
          <tbody>
            {data.debts.map((debt) => (
              <DebtRow key={debt.id} debt={debt} privacy={privacy} />
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}

function InstallmentRow({
  row,
  privacy,
}: {
  row: DebtInstallmentDto;
  privacy: boolean;
}) {
  return (
    <tr data-debt-installment={row.index} data-debt-installment-paid={row.paid ? "1" : "0"}>
      <td className="tnum text-[12px]">{row.index}</td>
      <td className="tnum whitespace-nowrap text-[12px]">{formatDate(row.due_on)}</td>
      <td className="text-right text-[12px]">
        <Money value={row.payment} privacy={privacy} />
      </td>
      <td className="text-right text-[12px]">
        <Money value={row.interest} privacy={privacy} />
      </td>
      <td className="text-right text-[12px]">
        <Money value={row.principal} privacy={privacy} />
      </td>
      <td className="text-right text-[12px]">
        <Money value={row.balance} privacy={privacy} />
      </td>
      <td className="whitespace-nowrap text-[11px] text-muted">
        {row.paid ? it.debts.paidBadge : it.debts.futureBadge}
      </td>
    </tr>
  );
}

function ScheduleTab({ data, privacy }: { data: DebtsDto; privacy: boolean }) {
  const detail = data.selected;
  if (!detail || detail.schedule.length === 0) {
    return (
      <p className="py-6 text-[13px] text-muted" data-debt-schedule-empty="1">
        {it.debts.scheduleEmpty}
      </p>
    );
  }
  return (
    <div className="space-y-2" data-debt-schedule={detail.schedule.length}>
      <p className="text-[12px] text-muted">
        {installmentsLabel(detail.total_installments)}
        {detail.truncated
          ? ` · ${it.debts.truncated
              .replace("{shown}", String(detail.schedule.length))
              .replace("{total}", String(detail.total_installments))}`
          : ""}
      </p>
      <div
        className="max-h-[calc(100dvh-360px)] overflow-auto"
        role="region"
        aria-label={it.debts.scheduleTable}
        tabIndex={0}
      >
        <table className="grid" aria-label={it.debts.scheduleTable}>
          <caption className="sr-only">{it.debts.scheduleTable}</caption>
          <thead>
            <tr>
              <th>{it.debts.index}</th>
              <th>{it.debts.dueOn}</th>
              <th className="text-right">{it.debts.payment}</th>
              <th className="text-right">{it.debts.interest}</th>
              <th className="text-right">{it.debts.capital}</th>
              <th className="text-right">{it.debts.balance}</th>
              <th>{it.debts.status}</th>
            </tr>
          </thead>
          <tbody>
            {detail.schedule.map((row) => (
              <InstallmentRow key={row.index} row={row} privacy={privacy} />
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}

function SimulationsTab({ data, privacy }: { data: DebtsDto; privacy: boolean }) {
  const detail = data.selected;
  if (!detail) return null;
  const early = detail.early;
  const reset = detail.reset;
  return (
    <div className="space-y-6" data-debt-simulations>
      <section aria-label={it.debts.early}>
        <h2 className="label">{it.debts.early}</h2>
        <p className="mt-1 max-w-[68ch] text-[12px] text-muted">{it.debts.earlyHint}</p>
        {early ? (
          <table className="grid mt-3" aria-label={it.debts.early} data-debt-early={early.mode}>
            <tbody>
              <tr data-debt-early-residual={early.residual_before.minor}>
                <th scope="row">{it.debts.residualBefore}</th>
                <td className="text-right">
                  <Money value={early.residual_before} privacy={privacy} />
                </td>
              </tr>
              <tr>
                <th scope="row">{it.debts.earlyAmount}</th>
                <td className="text-right">
                  <Money value={early.amount} privacy={privacy} />
                </td>
              </tr>
              <tr data-debt-early-payment={early.new_payment.minor}>
                <th scope="row">{it.debts.newPayment}</th>
                <td className="text-right">
                  <Money value={early.new_payment} privacy={privacy} />
                </td>
              </tr>
              <tr data-debt-early-months={early.new_months}>
                <th scope="row">{it.debts.newMonths}</th>
                <td className="tnum text-right">{installmentsLabel(early.new_months)}</td>
              </tr>
              <tr>
                <th scope="row">{it.debts.interestBefore}</th>
                <td className="text-right">
                  <Money value={early.interest_before} privacy={privacy} />
                </td>
              </tr>
              <tr>
                <th scope="row">{it.debts.interestAfter}</th>
                <td className="text-right">
                  <Money value={early.interest_after} privacy={privacy} />
                </td>
              </tr>
              <tr data-debt-early-saved={early.interest_saved.minor}>
                <th scope="row">{it.debts.interestSaved}</th>
                <td className="text-right">
                  <Money value={early.interest_saved} privacy={privacy} tone="signed" />
                </td>
              </tr>
            </tbody>
          </table>
        ) : (
          <p className="mt-2 text-[12px] text-muted">{it.debts.notSimulated}</p>
        )}
      </section>

      <section aria-label={it.debts.reset} className="border-t border-line pt-4">
        <h2 className="label">{it.debts.reset}</h2>
        <p className="mt-1 max-w-[68ch] text-[12px] text-muted">{it.debts.resetHint}</p>
        {reset ? (
          <table className="grid mt-3" aria-label={it.debts.reset} data-debt-reset={reset.new_rate}>
            <tbody>
              <tr>
                <th scope="row">{it.debts.newRate}</th>
                <td className="tnum text-right">{rateLabel(reset.new_rate)}</td>
              </tr>
              <tr data-debt-reset-payment={reset.new_payment.minor}>
                <th scope="row">{it.debts.resetPayment}</th>
                <td className="text-right">
                  <Money value={reset.new_payment} privacy={privacy} />
                </td>
              </tr>
              <tr data-debt-reset-delta={reset.payment_delta.minor}>
                <th scope="row">{it.debts.paymentDelta}</th>
                <td className="text-right">
                  <Money value={reset.payment_delta} privacy={privacy} tone="signed" />
                </td>
              </tr>
              <tr>
                <th scope="row">{it.debts.interestDelta}</th>
                <td className="text-right">
                  <Money value={reset.interest_delta} privacy={privacy} tone="signed" />
                </td>
              </tr>
            </tbody>
          </table>
        ) : (
          <p className="mt-2 text-[12px] text-muted">{it.debts.notSimulated}</p>
        )}
      </section>
    </div>
  );
}

/** Campi della simulazione: il calcolo è del motore, qui si raccolgono i valori. */
function SimulationForm({
  onEarly,
  onReset,
}: {
  onEarly: (amount: string, mode: string) => void;
  onReset: (rate: string) => void;
}) {
  const [amount, setAmount] = useState("");
  const [mode, setMode] = useState("duration");
  const [rate, setRate] = useState("");

  return (
    <div className="space-y-4">
      <div>
        <label className="block">
          <span className="label">{it.debts.earlyAmount}</span>
          <div className="mt-1 flex gap-2">
            <input
              className="field h-8 min-w-0 flex-1 text-[12px]"
              value={amount}
              onChange={(event) => setAmount(event.target.value)}
              inputMode="decimal"
              placeholder={it.debts.earlyAmountPlaceholder}
              data-debt-early-input
            />
            <button
              type="button"
              className="btn h-8 px-2 text-[12px]"
              onClick={() => onEarly(amount, mode)}
              data-debt-early-apply
            >
              {it.debts.calculate}
            </button>
          </div>
        </label>
        <label className="mt-2 block">
          <span className="label">{it.debts.earlyMode}</span>
          <select
            className="field mt-1 h-8 w-full text-[12px]"
            value={mode}
            onChange={(event) => setMode(event.target.value)}
          >
            <option value="duration">{it.debts.modeDuration}</option>
            <option value="payment">{it.debts.modePayment}</option>
          </select>
        </label>
      </div>
      <div className="border-t border-line pt-3">
        <label className="block">
          <span className="label">{it.debts.newRate}</span>
          <div className="mt-1 flex gap-2">
            <input
              className="field h-8 min-w-0 flex-1 text-[12px]"
              value={rate}
              onChange={(event) => setRate(event.target.value)}
              inputMode="decimal"
              placeholder={it.debts.newRatePlaceholder}
              data-debt-reset-input
            />
            <button
              type="button"
              className="btn h-8 px-2 text-[12px]"
              onClick={() => onReset(rate)}
              data-debt-reset-apply
            >
              {it.debts.calculate}
            </button>
          </div>
        </label>
      </div>
    </div>
  );
}

/** Un solo impianto per la schermata e per le storie: cambia solo l'origine dei dati. */
export function DebtsView({
  data,
  privacy = false,
  simError,
  picker,
  embedded = true,
  onEarly = () => {},
  onReset = () => {},
}: {
  data: DebtsDto;
  privacy?: boolean;
  simError?: string | null;
  picker?: ReactNode;
  /** Le storie fuori dalla shell hanno bisogno del proprio `main` e del `h1`. */
  embedded?: boolean;
  onEarly?: (amount: string, mode: string) => void;
  onReset?: (rate: string) => void;
}) {
  const selectedName =
    data.debts.find((debt) => debt.id === data.selected?.loan_id)?.name ?? "—";
  return (
    <div
      data-debts-ready="1"
      data-debts-total={data.total_outstanding.minor}
      data-debts-open={data.open_count}
      data-debts-schedule={data.selected?.schedule.length ?? 0}
      data-debts-loan={data.selected?.loan_id ?? ""}
      data-debts-as-of={data.as_of}
    >
      <Scheda
        embedded={embedded}
        title={it.debts.title}
        question={it.debts.question}
        period={formatDate(data.as_of)}
        figure={
          data.empty ? "—" : <Money value={data.total_outstanding} privacy={privacy} />
        }
        tabs={[
          {
            label: it.debts.overview,
            content: data.empty ? (
              <p className="py-6 text-[13px] text-muted" data-debts-empty="1">
                {it.debts.empty}
              </p>
            ) : (
              <OverviewTab data={data} privacy={privacy} />
            ),
          },
          {
            label: it.debts.schedule,
            content: <ScheduleTab data={data} privacy={privacy} />,
          },
          {
            label: it.debts.simulations,
            content: (
              <>
                {simError && (
                  <p role="alert" className="mb-3 text-[12px] text-neg" data-debts-sim-error>
                    {simError}
                  </p>
                )}
                <p className="mb-3 text-[12px] text-muted">{it.debts.note}</p>
                <SimulationsTab data={data} privacy={privacy} />
              </>
            ),
          },
        ]}
        margin={
          <div className="space-y-4">
            {picker ?? (
              <div>
                <h2 className="label">{it.debts.debt}</h2>
                <p className="mt-1 text-[12px]" data-debts-selected>
                  {selectedName}
                </p>
              </div>
            )}
            <div>
              <h2 className="label">{it.debts.rule}</h2>
              <p className="mt-1 text-[11px] leading-relaxed text-muted" data-debt-rule>
                {data.rule}
              </p>
            </div>
            {!data.empty && data.missing.length > 0 && (
              <div data-debt-missing>
                <h2 className="label">{it.debts.missing}</h2>
                <ul className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted">
                  {data.missing.map((line) => (
                    <li key={line}>{line}</li>
                  ))}
                </ul>
              </div>
            )}
            {!data.empty && <SimulationForm onEarly={onEarly} onReset={onReset} />}
          </div>
        }
      />
    </div>
  );
}

/** PAT-6 — Debiti e prestiti: i numeri arrivano tutti da `debts()`. */
export function Debts({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = period.end;
  const [selected, setSelected] = useState("");
  const [early, setEarly] = useState<{ amount: string; mode: string } | null>(null);
  const [rate, setRate] = useState<string | null>(null);
  const [data, setData] = useState<DebtsDto | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [simError, setSimError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    void debts({
      as_of: asOf,
      loan_id: selected || null,
      early_amount: early?.amount ?? null,
      early_mode: early?.mode ?? null,
      new_rate: rate,
    })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
        setSimError(null);
        if (!selected && next.selected) setSelected(next.selected.loan_id);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        const message = errorText(cause);
        // Un parametro della simulazione rifiutato non deve cancellare la pagina.
        setData((current) => {
          if (current) setSimError(it.debts.simulationInvalid);
          else setError(message);
          return current;
        });
      });
    return () => {
      cancelled = true;
    };
  }, [asOf, selected, early, rate, attempt]);

  if (error && !data) {
    return (
      <Scheda
        embedded
        title={it.debts.title}
        question={it.debts.question}
        period={formatDate(asOf)}
        figure="—"
        tabs={[
          {
            label: it.debts.overview,
            content: (
              <div className="py-6">
                <p className="text-[12px] text-neg" role="alert" data-debts-error>
                  {it.debts.failed.replace("{message}", error)}
                </p>
                <button
                  type="button"
                  className="btn btn-ghost mt-3 h-8 px-2 text-[12px]"
                  onClick={() => setAttempt((value) => value + 1)}
                  data-debts-retry
                >
                  {it.debts.retry}
                </button>
              </div>
            ),
          },
        ]}
      />
    );
  }

  // Con dati già letti la scheda resta in pagina durante la nuova richiesta:
  // altrimenti la scheda aperta tornerebbe alla prima a ogni simulazione.
  if (!data) {
    return (
      <Scheda
        embedded
        title={it.debts.title}
        question={it.debts.question}
        period={formatDate(asOf)}
        figure="—"
        tabs={[
          {
            label: it.debts.overview,
            content: (
              <p className="py-6 text-[12px] text-muted" data-debts-loading>
                {it.debts.loading}
              </p>
            ),
          },
        ]}
      />
    );
  }

  const picker =
    data.debts.length > 1 ? (
      <label>
        <span className="label">{it.debts.debt}</span>
        <select
          className="field mt-1 h-8 w-full text-[12px]"
          value={selected || data.selected?.loan_id || ""}
          onChange={(event) => {
            setSelected(event.target.value);
            setEarly(null);
            setRate(null);
          }}
          aria-label={it.debts.debt}
          data-debts-select
        >
          {data.debts.map((debt) => (
            <option key={debt.id} value={debt.id}>
              {debt.name}
            </option>
          ))}
        </select>
      </label>
    ) : undefined;

  return (
    <DebtsView
      data={data}
      privacy={privacy}
      simError={simError}
      picker={picker}
      onEarly={(amount, mode) => setEarly({ amount, mode })}
      onReset={(value) => setRate(value)}
    />
  );
}
