import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type {
  LifeEventDto,
  LifeEventSaveRequest,
  LifeLineDto,
  LifeLineYearDto,
} from "../bindings.specta";
import { Scheda } from "../components/EditorialTemplates";
import { Money, signed } from "../components/Money";
import { deleteLifeEvent, runLifeLine, saveLifeEvent } from "../lib/backend";
import { formatDate } from "../lib/format";
import { it } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Data gg/mm/aaaa (come dal motore) o aaaa-mm-gg → aaaa-mm-gg per `<input type="date">`. */
function toIsoDate(text: string): string {
  const trimmed = text.trim();
  if (/^\d{4}-\d{2}-\d{2}$/.test(trimmed)) return trimmed;
  const parts = trimmed.split("/");
  if (parts.length === 3) {
    const day = parts[0] ?? "";
    const month = parts[1] ?? "";
    const year = parts[2] ?? "";
    return `${year}-${month.padStart(2, "0")}-${day.padStart(2, "0")}`;
  }
  return trimmed;
}

/** Form di un evento: gli stessi campi della richiesta di salvataggio, in testo. */
export type LifeLineForm = {
  id: string | null;
  name: string;
  kind: string;
  effect: string;
  recurrence: string;
  amount: string;
  starts_on: string;
  ends_on: string;
  goal_id: string;
  note: string;
};

export function lifeLineFormDefaults(): LifeLineForm {
  return {
    id: null,
    name: "",
    kind: "child",
    effect: "spending",
    recurrence: "recurring",
    amount: "",
    starts_on: "",
    ends_on: "",
    goal_id: "",
    note: "",
  };
}

export function lifeLineFormFromEvent(event: LifeEventDto): LifeLineForm {
  return {
    id: event.id,
    name: event.name,
    kind: event.kind,
    effect: event.effect,
    recurrence: event.recurrence,
    amount: event.amount.minor === 0 ? "" : String(event.amount.minor / 100),
    starts_on: toIsoDate(event.starts_on),
    ends_on: event.ends_on ? toIsoDate(event.ends_on) : "",
    goal_id: event.goal_id ?? "",
    note: event.note,
  };
}

/** Etichette delle opzioni del form: solo dal catalogo i18n, mai hardcoded. */
function kindOptions(): Array<[string, string]> {
  return [
    ["retirement", it.lifeLine.kindRetirement],
    ["job-change", it.lifeLine.kindJobChange],
    ["home-purchase", it.lifeLine.kindHomePurchase],
    ["child", it.lifeLine.kindChild],
    ["one-off-expense", it.lifeLine.kindOneOff],
    ["inheritance", it.lifeLine.kindInheritance],
    ["other", it.lifeLine.kindOther],
  ];
}

function effectOptions(): Array<[string, string]> {
  return [
    ["income", it.lifeLine.effectIncome],
    ["spending", it.lifeLine.effectSpending],
    ["capital", it.lifeLine.effectCapital],
  ];
}

function recurrenceOptions(): Array<[string, string]> {
  return [
    ["once", it.lifeLine.recurrenceOnce],
    ["recurring", it.lifeLine.recurrenceRecurring],
  ];
}

/** Curva del capitale finale anno per anno, con marcatore sugli anni-evento. */
function CapitalCurve({ years, privacy }: { years: LifeLineYearDto[]; privacy: boolean }) {
  if (privacy) {
    return (
      <p className="text-[12px] text-muted" data-lifeline-curve-hidden="1">
        {it.lifeLine.curveHidden}
      </p>
    );
  }
  const width = 600;
  const height = 200;
  const max = Math.max(...years.map((year) => year.end.minor), 1);
  const points = years.map((year, index) => {
    const x = years.length === 1 ? width / 2 : (index / (years.length - 1)) * (width - 20) + 10;
    const y = height - 10 - (year.end.minor / max) * (height - 30);
    return { x, y, year };
  });
  const line = points.map((point) => `${point.x.toFixed(1)},${point.y.toFixed(1)}`).join(" ");
  return (
    <svg
      viewBox={`0 0 ${width} ${height}`}
      className="h-[200px] w-full"
      role="img"
      aria-label={it.lifeLine.curveLabel}
      data-lifeline-curve="1"
    >
      <polyline points={line} fill="none" stroke="currentColor" strokeWidth="2" />
      {points
        .filter((point) => point.year.event_ids.length > 0)
        .map((point) => (
          <g key={point.year.year}>
            <circle cx={point.x} cy={point.y} r="5" fill="currentColor" />
            <text x={point.x} y={point.y - 10} textAnchor="middle" fontSize="11" fill="currentColor">
              {point.year.event_ids.length}
            </text>
          </g>
        ))}
    </svg>
  );
}

/** Tabella anno per anno: vista tabellare alternativa alla curva (obbligatoria). */
function YearsTable({ years, privacy }: { years: LifeLineYearDto[]; privacy: boolean }) {
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-[12px]" data-lifeline-years-table="1">
        <caption className="sr-only">{it.lifeLine.yearsCaption}</caption>
        <thead>
          <tr className="border-b border-line text-left text-muted">
            <th scope="col" className="py-1 pr-2 font-normal">{it.lifeLine.year}</th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">{it.lifeLine.start}</th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">{it.lifeLine.income}</th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">{it.lifeLine.spending}</th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">{it.lifeLine.totalReturn}</th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">{it.lifeLine.capitalEvents}</th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">{it.lifeLine.end}</th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">{it.lifeLine.shortfall}</th>
            <th scope="col" className="py-1 font-normal">{it.lifeLine.eventsCol}</th>
          </tr>
        </thead>
        <tbody>
          {years.map((year) => (
            <tr
              key={year.year}
              className="border-b border-line/60 last:border-b-0"
              data-lifeline-year={year.year}
              data-lifeline-year-calendar={year.calendar_year}
              data-lifeline-year-start-minor={year.start.minor}
              data-lifeline-year-end-minor={year.end.minor}
              data-lifeline-year-shortfall-minor={year.shortfall.minor}
              data-lifeline-year-events={year.event_ids.join(",")}
            >
              <th scope="row" className="tnum whitespace-nowrap py-1 pr-2 text-left font-normal">
                {year.calendar_year}
              </th>
              <td className="tnum py-1 pr-2 text-right">
                <Money value={year.start} privacy={privacy} />
              </td>
              <td className="tnum py-1 pr-2 text-right">
                <Money value={year.income} privacy={privacy} />
              </td>
              <td className="tnum py-1 pr-2 text-right">
                <Money value={year.spending} privacy={privacy} />
              </td>
              <td className="tnum py-1 pr-2 text-right">
                <Money value={year.total_return} privacy={privacy} />
              </td>
              <td className="tnum py-1 pr-2 text-right">
                {year.capital_events.minor === 0 ? (
                  "—"
                ) : (
                  <span className={year.capital_events.minor > 0 ? "text-pos" : "text-neg"}>
                    {signed(year.capital_events, privacy)}
                  </span>
                )}
              </td>
              <td className="tnum py-1 pr-2 text-right">
                <Money value={year.end} privacy={privacy} />
              </td>
              <td className="tnum py-1 pr-2 text-right">
                {year.shortfall.minor === 0 ? (
                  "—"
                ) : (
                  <span className="text-neg">{signed(year.shortfall, privacy)}</span>
                )}
              </td>
              <td className="py-1">{year.event_ids.length > 0 ? `● ${year.event_ids.length}` : "—"}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** Elenco cronologico degli eventi con Modifica e Rimuovi. */
function EventsList({
  events,
  onEdit,
  onDelete,
  busy,
}: {
  events: LifeEventDto[];
  onEdit: (event: LifeEventDto) => void;
  onDelete: (event: LifeEventDto) => void;
  busy: boolean;
}) {
  if (events.length === 0) {
    return (
      <p className="text-[12px] text-muted" data-lifeline-no-events="1">
        {it.lifeLine.noEvents}
      </p>
    );
  }
  return (
    <ul className="grid gap-3">
      {events.map((event) => (
        <li
          key={event.id}
          className="grid gap-1 border-b border-line pb-3 last:border-b-0 last:pb-0"
          data-lifeline-event={event.id}
          data-lifeline-event-kind={event.kind}
          data-lifeline-event-effect={event.effect}
          data-lifeline-event-recurrence={event.recurrence}
          data-lifeline-event-amount-minor={event.amount.minor}
          data-lifeline-event-starts-on={event.starts_on}
          data-lifeline-event-goal-id={event.goal_id ?? ""}
        >
          <div className="flex flex-wrap items-baseline gap-x-3">
            <span className="text-[13px] font-560">{event.name}</span>
            <span className="text-[11px] text-muted">
              {event.kind_label} · {event.effect_label} · {event.recurrence_label}
            </span>
            <span
              className={`tnum text-[12px] ${event.amount.minor > 0 ? "text-pos" : event.amount.minor < 0 ? "text-neg" : ""}`}
            >
              {signed(event.amount, false)}
            </span>
            <span className="text-[11px] text-muted">
              {formatDate(event.starts_on)}
              {event.ends_on ? ` – ${formatDate(event.ends_on)}` : ""}
            </span>
          </div>
          {event.goal_name && (
            <p className="text-[11px] text-muted">
              {it.lifeLine.linkedGoal}: {event.goal_name}
            </p>
          )}
          {event.note && <p className="text-[11px] text-muted">{event.note}</p>}
          <div className="flex gap-2">
            <button
              type="button"
              className="btn h-7 text-[11px]"
              disabled={busy}
              onClick={() => onEdit(event)}
              data-lifeline-event-edit={event.id}
            >
              {it.lifeLine.edit}
            </button>
            <button
              type="button"
              className="btn h-7 text-[11px]"
              disabled={busy}
              onClick={() => onDelete(event)}
              data-lifeline-event-delete={event.id}
            >
              {it.lifeLine.remove}
            </button>
          </div>
        </li>
      ))}
    </ul>
  );
}

function LifeLineView({
  data,
  privacy,
  busy,
  ready,
  error,
  asOf,
  form,
  onFormChange,
  onSave,
  onEdit,
  onCancelEdit,
  onDelete,
  saving,
  saveError,
  onRetry,
}: {
  data: LifeLineDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  asOf: string;
  form: LifeLineForm;
  onFormChange: (patch: Partial<LifeLineForm>) => void;
  onSave: () => void;
  onEdit: (event: LifeEventDto) => void;
  onCancelEdit: () => void;
  onDelete: (event: LifeEventDto) => void;
  saving: boolean;
  saveError: string | null;
  onRetry: () => void;
}) {
  const figure =
    data && data.totals.depletion_year !== null
      ? it.lifeLine.depleted.replace("{year}", String(data.totals.depletion_year))
      : data && !data.empty
        ? <Money value={data.totals.final_capital} privacy={privacy} />
        : "—";
  return (
    <div
      data-lifeline-ready={ready ? "1" : "0"}
      data-lifeline-busy={busy ? "1" : "0"}
      data-lifeline-as-of={data?.as_of ?? asOf}
      data-lifeline-empty={data?.empty ? "1" : "0"}
      data-lifeline-final-minor={data ? String(data.totals.final_capital.minor) : ""}
      data-lifeline-baseline-minor={data ? String(data.totals.baseline_final.minor) : ""}
      data-lifeline-impact-minor={data ? String(data.totals.impact.minor) : ""}
      data-lifeline-depletion-year={data?.totals.depletion_year ?? ""}
      data-lifeline-events={String(data?.events.length ?? 0)}
    >
      <Scheda
        embedded
        title={it.lifeLine.title}
        question={it.lifeLine.question}
        period={formatDate(data?.as_of ?? asOf)}
        figure={figure}
        tabs={[
          {
            label: it.lifeLine.tab,
            content: data ? (
              <div className="grid gap-5">
                {error && (
                  <div role="alert" className="grid gap-2 text-[12px] text-neg">
                    <span>{it.lifeLine.failed.replace("{message}", error)}</span>
                    <button
                      type="button"
                      className="btn h-7 w-fit text-[11px]"
                      onClick={onRetry}
                      data-lifeline-retry
                    >
                      {it.lifeLine.retry}
                    </button>
                  </div>
                )}
                {data.empty && (
                  <p className="text-[12px] text-muted" data-lifeline-empty-note="1">
                    {it.lifeLine.empty}
                  </p>
                )}
                <section aria-label={it.lifeLine.timeline} className="grid gap-3">
                  <h2 className="text-[14px] font-560">{it.lifeLine.timeline}</h2>
                  <CapitalCurve years={data.years} privacy={privacy} />
                  <YearsTable years={data.years} privacy={privacy} />
                </section>
                <section aria-label={it.lifeLine.events} className="grid gap-3 border-t border-line pt-4">
                  <h2 className="text-[14px] font-560">{it.lifeLine.events}</h2>
                  <EventsList events={data.events} onEdit={onEdit} onDelete={onDelete} busy={saving} />
                  <form
                    className="grid gap-2"
                    onSubmit={(event) => {
                      event.preventDefault();
                      onSave();
                    }}
                    data-lifeline-form="1"
                  >
                    <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
                      <label className="text-[11px] text-muted">
                        {it.lifeLine.eventName}
                        <input
                          className="field mt-1 w-full"
                          value={form.name}
                          onChange={(event) => onFormChange({ name: event.target.value })}
                          required
                          data-lifeline-field="name"
                        />
                      </label>
                      <label className="text-[11px] text-muted">
                        {it.lifeLine.eventKind}
                        <select
                          className="field mt-1 w-full"
                          value={form.kind}
                          onChange={(event) => onFormChange({ kind: event.target.value })}
                          data-lifeline-field="kind"
                        >
                          {kindOptions().map(([value, label]) => (
                            <option key={value} value={value}>
                              {label}
                            </option>
                          ))}
                        </select>
                      </label>
                      <label className="text-[11px] text-muted">
                        {it.lifeLine.eventEffect}
                        <select
                          className="field mt-1 w-full"
                          value={form.effect}
                          onChange={(event) => onFormChange({ effect: event.target.value })}
                          data-lifeline-field="effect"
                        >
                          {effectOptions().map(([value, label]) => (
                            <option key={value} value={value}>
                              {label}
                            </option>
                          ))}
                        </select>
                      </label>
                      <label className="text-[11px] text-muted">
                        {it.lifeLine.eventRecurrence}
                        <select
                          className="field mt-1 w-full"
                          value={form.recurrence}
                          onChange={(event) => onFormChange({ recurrence: event.target.value })}
                          data-lifeline-field="recurrence"
                        >
                          {recurrenceOptions().map(([value, label]) => (
                            <option key={value} value={value}>
                              {label}
                            </option>
                          ))}
                        </select>
                      </label>
                      <label className="text-[11px] text-muted">
                        {it.lifeLine.eventAmount}
                        <input
                          className="field mt-1 w-full tnum"
                          inputMode="decimal"
                          placeholder={it.lifeLine.eventAmountPlaceholder}
                          value={form.amount}
                          onChange={(event) => onFormChange({ amount: event.target.value })}
                          required
                          data-lifeline-field="amount"
                        />
                      </label>
                      <label className="text-[11px] text-muted">
                        {it.lifeLine.eventStartsOn}
                        <input
                          type="date"
                          className="field mt-1 w-full"
                          value={form.starts_on}
                          onChange={(event) => onFormChange({ starts_on: event.target.value })}
                          required
                          data-lifeline-field="starts_on"
                        />
                      </label>
                      {form.recurrence === "recurring" && (
                        <label className="text-[11px] text-muted">
                          {it.lifeLine.eventEndsOn}
                          <input
                            type="date"
                            className="field mt-1 w-full"
                            value={form.ends_on}
                            onChange={(event) => onFormChange({ ends_on: event.target.value })}
                            data-lifeline-field="ends_on"
                          />
                        </label>
                      )}
                      <label className="text-[11px] text-muted">
                        {it.lifeLine.eventGoal}
                        <select
                          className="field mt-1 w-full"
                          value={form.goal_id}
                          onChange={(event) => onFormChange({ goal_id: event.target.value })}
                          data-lifeline-field="goal_id"
                        >
                          <option value="">{it.lifeLine.noGoal}</option>
                          {data.goals.map((goal) => (
                            <option key={goal.id} value={goal.id}>
                              {goal.name}
                            </option>
                          ))}
                        </select>
                      </label>
                      <label className="text-[11px] text-muted">
                        {it.lifeLine.eventNote}
                        <input
                          className="field mt-1 w-full"
                          value={form.note}
                          onChange={(event) => onFormChange({ note: event.target.value })}
                          data-lifeline-field="note"
                        />
                      </label>
                    </div>
                    <p className="text-[11px] text-muted">{it.lifeLine.amountHint}</p>
                    {saveError && (
                      <p role="alert" className="text-[12px] text-neg" data-lifeline-save-error="1">
                        {saveError}
                      </p>
                    )}
                    <div className="flex gap-2">
                      <button
                        type="submit"
                        className="btn h-8 text-[12px]"
                        disabled={saving}
                        data-lifeline-save
                      >
                        {saving ? it.lifeLine.saving : form.id ? it.lifeLine.update : it.lifeLine.add}
                      </button>
                      {form.id && (
                        <button
                          type="button"
                          className="btn h-8 text-[12px]"
                          disabled={saving}
                          onClick={onCancelEdit}
                          data-lifeline-cancel-edit
                        >
                          {it.lifeLine.cancel}
                        </button>
                      )}
                    </div>
                  </form>
                </section>
                <section aria-label={it.lifeLine.baseline} className="grid gap-3 border-t border-line pt-4">
                  <h2 className="text-[14px] font-560">{it.lifeLine.baseline}</h2>
                  <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
                    <div>
                      <dt className="label">{it.lifeLine.baselineFinal}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.totals.baseline_final} privacy={privacy} />
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.lifeLine.impact}</dt>
                      <dd className="tnum mt-0.5">
                        <span className={data.totals.impact.minor > 0 ? "text-pos" : data.totals.impact.minor < 0 ? "text-neg" : ""}>
                          {signed(data.totals.impact, privacy)}
                        </span>
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.lifeLine.firstBelow}</dt>
                      <dd className="tnum mt-0.5">
                        {data.totals.first_below_baseline_year === null
                          ? it.lifeLine.never
                          : it.lifeLine.yearN.replace(
                              "{year}",
                              String(data.totals.first_below_baseline_year),
                            )}
                      </dd>
                    </div>
                  </dl>
                </section>
                {data.linked_goals.length > 0 && (
                  <section aria-label={it.lifeLine.linkedGoals} className="grid gap-3 border-t border-line pt-4">
                    <h2 className="text-[14px] font-560">{it.lifeLine.linkedGoals}</h2>
                    <ul className="grid gap-3">
                      {data.linked_goals.map((linked) => (
                        <li
                          key={linked.event_id}
                          className="grid gap-1 border-b border-line pb-3 last:border-b-0 last:pb-0 text-[12px]"
                          data-lifeline-linked-goal={linked.goal_id}
                          data-lifeline-linked-goal-gap-minor={linked.gap.minor}
                          data-lifeline-linked-goal-monthly-minor={linked.monthly_needed?.minor ?? ""}
                          data-lifeline-linked-goal-aligned={linked.aligned ? "1" : "0"}
                        >
                          <div className="flex flex-wrap gap-x-3">
                            <span className="font-560">{linked.event_name}</span>
                            <span className="text-muted">→ {linked.goal_name}</span>
                          </div>
                          <dl className="grid grid-cols-2 gap-x-6 gap-y-2 md:grid-cols-4">
                            <div>
                              <dt className="label">{it.lifeLine.goalTarget}</dt>
                              <dd className="tnum mt-0.5">
                                <Money value={linked.target} privacy={privacy} />
                              </dd>
                            </div>
                            <div>
                              <dt className="label">{it.lifeLine.goalGap}</dt>
                              <dd className="tnum mt-0.5">
                                <Money value={linked.gap} privacy={privacy} />
                              </dd>
                            </div>
                            <div>
                              <dt className="label">{it.lifeLine.goalMonthly}</dt>
                              <dd className="tnum mt-0.5">
                                {linked.monthly_needed ? (
                                  <Money value={linked.monthly_needed} privacy={privacy} />
                                ) : (
                                  "—"
                                )}
                              </dd>
                            </div>
                            <div>
                              <dt className="label">{it.lifeLine.goalDate}</dt>
                              <dd className="tnum mt-0.5">{formatDate(linked.target_on)}</dd>
                              <dd className="mt-0.5 text-[11px] text-muted">
                                {linked.aligned ? it.lifeLine.aligned : it.lifeLine.notAligned}
                              </dd>
                            </div>
                          </dl>
                        </li>
                      ))}
                    </ul>
                  </section>
                )}
                <section aria-label={it.lifeLine.feed} className="grid gap-3 border-t border-line pt-4">
                  <h2 className="text-[14px] font-560">{it.lifeLine.feed}</h2>
                  <p className="text-[12px] text-muted">{it.lifeLine.feedText}</p>
                  <div className="overflow-x-auto">
                    <table className="w-full text-[12px]" data-lifeline-adjustments-table="1">
                      <caption className="sr-only">{it.lifeLine.feedCaption}</caption>
                      <thead>
                        <tr className="border-b border-line text-left text-muted">
                          <th scope="col" className="py-1 pr-2 font-normal">{it.lifeLine.year}</th>
                          <th scope="col" className="py-1 pr-2 text-right font-normal">{it.lifeLine.incomeDelta}</th>
                          <th scope="col" className="py-1 pr-2 text-right font-normal">{it.lifeLine.spendingDelta}</th>
                          <th scope="col" className="py-1 text-right font-normal">{it.lifeLine.capitalDelta}</th>
                        </tr>
                      </thead>
                      <tbody>
                        {data.adjustments.map((item) => (
                          <tr
                            key={item.year}
                            className="border-b border-line/60 last:border-b-0"
                            data-lifeline-adjustment-year={item.year}
                            data-lifeline-adjustment-income-minor={item.income_delta.minor}
                            data-lifeline-adjustment-spending-minor={item.spending_delta.minor}
                            data-lifeline-adjustment-capital-minor={item.capital_delta.minor}
                          >
                            <th scope="row" className="tnum py-1 pr-2 text-left font-normal">
                              {item.year}
                            </th>
                            <td className="tnum py-1 pr-2 text-right">
                              {item.income_delta.minor === 0 ? "—" : signed(item.income_delta, privacy)}
                            </td>
                            <td className="tnum py-1 pr-2 text-right">
                              {item.spending_delta.minor === 0 ? "—" : signed(item.spending_delta, privacy)}
                            </td>
                            <td className="tnum py-1 text-right">
                              {item.capital_delta.minor === 0 ? "—" : signed(item.capital_delta, privacy)}
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </section>
              </div>
            ) : error ? (
              <div role="alert" className="grid gap-2 py-6 text-[12px] text-neg">
                <span>{it.lifeLine.failed.replace("{message}", error)}</span>
                <button
                  type="button"
                  className="btn h-7 w-fit text-[11px]"
                  onClick={onRetry}
                  data-lifeline-retry
                >
                  {it.lifeLine.retry}
                </button>
              </div>
            ) : (
              <p className="py-6 text-[12px] text-muted" data-lifeline-loading="1">
                {it.lifeLine.loading}
              </p>
            ),
          },
        ]}
        margin={
          <div
            role="region"
            tabIndex={0}
            className="grid max-h-[calc(100vh-290px)] content-start gap-3 overflow-auto pr-1"
            aria-label={it.lifeLine.assumptions}
          >
            <div>
              <h2 className="label">{it.lifeLine.label}</h2>
              <p className="mt-1 text-[11px] leading-relaxed text-muted" data-lifeline-label>
                {it.lifeLine.simulated}
              </p>
            </div>
            {data && (
              <div>
                <h2 className="label">{it.lifeLine.assumptions}</h2>
                <dl className="mt-1 grid gap-2 text-[11px] text-muted" data-lifeline-assumptions>
                  <div className="flex justify-between gap-2">
                    <dt>{it.lifeLine.initialCapital}</dt>
                    <dd className="tnum">
                      <Money value={data.assumptions.initial_capital} privacy={privacy} />
                    </dd>
                  </div>
                  <div className="flex justify-between gap-2">
                    <dt>{it.lifeLine.netWorth}</dt>
                    <dd className="tnum">
                      <Money value={data.assumptions.net_worth} privacy={privacy} />
                    </dd>
                  </div>
                  <div className="flex justify-between gap-2">
                    <dt>{it.lifeLine.nonWithdrawable}</dt>
                    <dd className="tnum">
                      <Money value={data.assumptions.non_withdrawable} privacy={privacy} />
                    </dd>
                  </div>
                  <div className="flex justify-between gap-2">
                    <dt>{it.lifeLine.baseIncome}</dt>
                    <dd className="tnum">
                      <Money value={data.assumptions.base_income} privacy={privacy} />
                    </dd>
                  </div>
                  <div className="flex justify-between gap-2">
                    <dt>{it.lifeLine.baseSpending}</dt>
                    <dd className="tnum">
                      <Money value={data.assumptions.base_spending} privacy={privacy} />
                    </dd>
                  </div>
                  <div className="flex justify-between gap-2">
                    <dt>{it.lifeLine.incomeWindow}</dt>
                    <dd className="tnum text-right">{data.assumptions.income_window}</dd>
                  </div>
                  <div className="flex justify-between gap-2">
                    <dt>{it.lifeLine.netReturn}</dt>
                    <dd className="tnum">{data.assumptions.net_return_percent} %</dd>
                  </div>
                  <div className="flex justify-between gap-2">
                    <dt>{it.lifeLine.inflation}</dt>
                    <dd className="tnum">{data.assumptions.inflation_percent} %</dd>
                  </div>
                  <div className="flex justify-between gap-2">
                    <dt>{it.lifeLine.horizon}</dt>
                    <dd className="tnum">{data.assumptions.horizon_years}</dd>
                  </div>
                </dl>
              </div>
            )}
            <div>
              <h2 className="label">{it.lifeLine.rule}</h2>
              <p className="mt-1 text-[11px] leading-relaxed text-muted" data-lifeline-rule>
                {data?.rule ?? "—"}
              </p>
            </div>
            {data && data.missing.length > 0 && (
              <div data-lifeline-missing>
                <h2 className="label">{it.lifeLine.missing}</h2>
                <ul className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted">
                  {data.missing.map((line) => (
                    <li key={line}>{line}</li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        }
      />
    </div>
  );
}

/**
 * PIA-8 — Linea della vita, template T1.
 *
 * Proiezione deterministica anno per anno con eventi pianificati (motore
 * Rust, `POST /api/planning/lifeline`); l'interfaccia formatta soltanto.
 * Gli eventi si salvano e si cancellano con `snapshot_command`; la pagina
 * non lancia il Monte Carlo, lo alimenta con il vettore degli aggiustamenti
 * annui (E6). Etichetta fissa: «Scenario simulato, non previsione».
 */
export function LifeLine({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = period.end;
  const [data, setData] = useState<LifeLineDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [form, setForm] = useState<LifeLineForm>(lifeLineFormDefaults);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void runLifeLine({
      as_of: asOf,
      initial_capital: null,
      base_income: null,
      base_spending: null,
      net_return_percent: null,
      inflation_percent: null,
      horizon_years: 20,
      events: [],
    })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setData(null);
        setError(errorText(cause));
      })
      .finally(() => {
        if (cancelled) return;
        setBusy(false);
        setReady(true);
      });
    return () => {
      cancelled = true;
    };
  }, [asOf, attempt]);

  const patchForm = (patch: Partial<LifeLineForm>) =>
    setForm((current) => ({ ...current, ...patch }));

  const saveRequest = (current: LifeLineForm): LifeEventSaveRequest => ({
    id: current.id,
    name: current.name,
    kind: current.kind,
    effect: current.effect,
    recurrence: current.recurrence,
    amount: current.amount,
    starts_on: current.starts_on,
    ends_on: current.ends_on === "" ? null : current.ends_on,
    goal_id: current.goal_id === "" ? null : current.goal_id,
    note: current.note === "" ? null : current.note,
    as_of: asOf,
    net_return_percent: null,
    inflation_percent: null,
    horizon_years: 20,
  });

  const onSave = () => {
    setSaving(true);
    setSaveError(null);
    void saveLifeEvent(saveRequest(form))
      .then((next) => {
        setData(next);
        setForm(lifeLineFormDefaults());
      })
      .catch((cause: unknown) => setSaveError(errorText(cause)))
      .finally(() => setSaving(false));
  };

  const onDelete = (event: LifeEventDto) => {
    setSaving(true);
    setSaveError(null);
    void deleteLifeEvent({
      id: event.id,
      as_of: asOf,
      net_return_percent: null,
      inflation_percent: null,
      horizon_years: 20,
    })
      .then((next) => {
        setData(next);
        if (form.id === event.id) setForm(lifeLineFormDefaults());
      })
      .catch((cause: unknown) => setSaveError(errorText(cause)))
      .finally(() => setSaving(false));
  };

  return (
    <LifeLineView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      form={form}
      onFormChange={patchForm}
      onSave={onSave}
      onEdit={(event) => {
        setForm(lifeLineFormFromEvent(event));
        setSaveError(null);
      }}
      onCancelEdit={() => {
        setForm(lifeLineFormDefaults());
        setSaveError(null);
      }}
      onDelete={onDelete}
      saving={saving}
      saveError={saveError}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function LifeLinePreview({
  data,
  privacy = false,
  error = null,
}: {
  data: LifeLineDto;
  privacy?: boolean;
  /** Solo per i test statici: mostra lo stato d'errore con Riprova. */
  error?: string | null;
}) {
  return (
    <LifeLineView
      data={data}
      privacy={privacy}
      busy={false}
      ready
      error={error}
      asOf={data.as_of}
      form={lifeLineFormDefaults()}
      onFormChange={() => undefined}
      onSave={() => undefined}
      onEdit={() => undefined}
      onCancelEdit={() => undefined}
      onDelete={() => undefined}
      saving={false}
      saveError={null}
      onRetry={() => undefined}
    />
  );
}
