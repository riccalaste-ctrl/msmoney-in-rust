import { useCallback, useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { EnvelopeDto, EnvelopesDto } from "../bindings.specta";
import { Progress } from "../components/Charts";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import {
  deleteEnvelope,
  envelopes as loadEnvelopes,
  saveEnvelope,
} from "../lib/backend";
import { formatDate, formatNumber } from "../lib/format";
import { it, tr } from "../lib/i18n";

/** Bozza del form: importi in testo, analizzati dal motore. */
export interface EnvelopeDraft {
  id: string | null;
  name: string;
  target: string;
  allocated: string;
  monthly: string;
  target_on: string;
}

export const EMPTY_DRAFT: EnvelopeDraft = {
  id: null,
  name: "",
  target: "",
  allocated: "0",
  monthly: "",
  target_on: "",
};

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function statusLabel(item: EnvelopeDto): string {
  if (item.status === "reached") return it.envelopes.statusReached;
  if (item.status === "on_track") return it.envelopes.statusOnTrack;
  if (item.status === "behind") return it.envelopes.statusBehind;
  if (item.status === "overdue") return it.envelopes.statusOverdue;
  return item.status_label;
}

function statusClass(item: EnvelopeDto): string {
  if (item.status === "reached" || item.status === "on_track") return "text-pos";
  if (item.status === "behind") return "text-warn";
  return "text-neg";
}

function statusTone(item: EnvelopeDto): "brand" | "warn" | "neg" {
  if (item.status === "behind") return "warn";
  if (item.status === "overdue") return "neg";
  return "brand";
}

function monthsText(months: number): string {
  if (months <= 1) return it.envelopes.monthLeft;
  return tr(it.envelopes.monthsLeft, { n: formatNumber(months) });
}

/** Form compatto: nome, obiettivo, riservato, data e versamento mensile. */
export function EnvelopeForm({
  draft,
  busy = false,
  onChange,
  onSave,
  onCancel,
}: {
  draft: EnvelopeDraft;
  busy?: boolean;
  onChange?: (draft: EnvelopeDraft) => void;
  onSave?: () => void;
  onCancel?: () => void;
}) {
  const set = (patch: Partial<EnvelopeDraft>) => onChange?.({ ...draft, ...patch });
  return (
    <form
      className="grid gap-2 border-t border-line pt-2"
      data-envelope-form={draft.id ? "edit" : "new"}
      onSubmit={(event) => {
        event.preventDefault();
        onSave?.();
      }}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h2 className="text-[14px] font-560">
          {draft.id ? it.envelopes.editTitle : it.envelopes.formTitle}
        </h2>
        <div className="flex items-center gap-2">
          <button
            type="submit"
            className="btn btn-primary h-7 px-3 text-[11px]"
            disabled={busy}
            data-envelope-submit
          >
            {it.envelopes.save}
          </button>
          {draft.id && (
            <button
              type="button"
              className="btn btn-ghost h-7 px-2 text-[11px]"
              onClick={onCancel}
              disabled={busy}
              data-envelope-cancel
            >
              {it.envelopes.cancel}
            </button>
          )}
        </div>
      </div>
      <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-5">
        <label className="text-[11px] text-muted">
          {it.envelopes.name}
          <input
            className="field mt-1 w-full"
            value={draft.name}
            onChange={(event) => set({ name: event.target.value })}
            required
            data-envelope-field="name"
          />
        </label>
        <label className="text-[11px] text-muted">
          {it.envelopes.targetOn}
          <input
            type="date"
            className="field mt-1 w-full"
            value={draft.target_on}
            onChange={(event) => set({ target_on: event.target.value })}
            required
            data-envelope-field="target_on"
          />
        </label>
        <label className="text-[11px] text-muted">
          {it.envelopes.target}
          <input
            className="field mt-1 w-full tnum"
            inputMode="decimal"
            placeholder={it.envelopes.targetPlaceholder}
            value={draft.target}
            onChange={(event) => set({ target: event.target.value })}
            required
            data-envelope-field="target"
          />
        </label>
        <label className="text-[11px] text-muted">
          {it.envelopes.allocated}
          <input
            className="field mt-1 w-full tnum"
            inputMode="decimal"
            placeholder={it.envelopes.allocatedPlaceholder}
            value={draft.allocated}
            onChange={(event) => set({ allocated: event.target.value })}
            data-envelope-field="allocated"
          />
        </label>
        <label className="text-[11px] text-muted">
          {it.envelopes.monthly}
          <input
            className="field mt-1 w-full tnum"
            inputMode="decimal"
            placeholder={it.envelopes.monthlyPlaceholder}
            value={draft.monthly}
            onChange={(event) => set({ monthly: event.target.value })}
            data-envelope-field="monthly"
          />
        </label>
      </div>
    </form>
  );
}

/** Corpo della pagina: riepilogo, buste con stato, form e regola. */
export function EnvelopesBody({
  data,
  privacy,
  draft,
  busy = false,
  error = null,
  onChange,
  onSave,
  onCancel,
  onEdit,
  onDelete,
}: {
  data: EnvelopesDto;
  privacy: boolean;
  /** Presente solo quando la pagina mostra il form. */
  draft?: EnvelopeDraft;
  busy?: boolean;
  error?: string | null;
  onChange?: (draft: EnvelopeDraft) => void;
  onSave?: () => void;
  onCancel?: () => void;
  onEdit?: (item: EnvelopeDto) => void;
  onDelete?: (id: string) => void;
}) {
  return (
    <div className="grid gap-3">
      <section aria-label={it.envelopes.summary} className="grid gap-2">
        <dl className="grid gap-x-6 gap-y-1 text-[11px] sm:grid-cols-4">
          <div data-envelopes-target-total className="border-b border-line/60 pb-1">
            <dt className="text-muted">{it.envelopes.targetTotal}</dt>
            <dd className="tnum mt-0.5 text-[15px] font-560">
              <Money value={data.target_total} privacy={privacy} />
            </dd>
          </div>
          <div data-envelopes-allocated-total className="border-b border-line/60 pb-1">
            <dt className="text-muted">{it.envelopes.allocatedTotal}</dt>
            <dd className="tnum mt-0.5 text-[15px] font-560">
              <Money value={data.allocated_total} privacy={privacy} />
            </dd>
          </div>
          <div data-envelopes-gap-total className="border-b border-line/60 pb-1">
            <dt className="text-muted">{it.envelopes.gapTotal}</dt>
            <dd className="tnum mt-0.5 text-[15px] font-560">
              <Money value={data.gap_total} privacy={privacy} />
            </dd>
          </div>
          <div data-envelopes-coverage className="border-b border-line/60 pb-1">
            <dt className="text-muted">{it.envelopes.coverage}</dt>
            <dd className="tnum mt-0.5 text-[15px] font-560">{data.coverage_label}</dd>
          </div>
        </dl>
        <p className="flex flex-wrap gap-x-3 gap-y-1 text-[11px] text-muted">
          <span data-envelopes-uncovered>
            {tr(it.envelopes.uncoveredLine, { n: formatNumber(data.uncovered) })}
          </span>
          <span>
            {it.envelopes.monthlyTotal}{" "}
            <Money value={data.monthly_total} privacy={privacy} />
          </span>
          <span data-envelopes-required-total>
            {it.envelopes.requiredTotal}{" "}
            <Money value={data.required_total} privacy={privacy} />
          </span>
        </p>
      </section>

      {data.items.length === 0 ? (
        <div className="grid gap-1" data-envelopes-empty>
          <p className="text-[12px] text-muted">{it.envelopes.empty}</p>
          {data.missing && (
            <p className="text-[10px] text-muted" data-envelopes-missing>
              {data.missing}
            </p>
          )}
        </div>
      ) : (
        <ul className="grid gap-2">
          {data.items.map((item) => (
            <li
              key={item.id}
              data-envelope={item.id}
              data-envelope-status={item.status}
              data-envelope-required={item.required.text}
              data-envelope-progress={item.progress_label}
              className="border-b border-line/50 pb-1.5"
            >
              <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                <span className="text-[12px] font-560">{item.name}</span>
                <span className={`text-[10px] ${statusClass(item)}`}>
                  {statusLabel(item)}
                </span>
                <span className="tnum ml-auto text-[12px]">
                  <span className="mr-1 text-[10px] text-muted">{it.envelopes.gapShort}</span>
                  <Money value={item.gap} privacy={privacy} />
                </span>
                <button
                  type="button"
                  className="btn btn-ghost h-6 shrink-0 px-1.5 text-[10px] text-muted"
                  onClick={() => onEdit?.(item)}
                  disabled={busy}
                  data-envelope-edit={item.id}
                  aria-label={`${it.envelopes.edit}: ${item.name}`}
                >
                  {it.envelopes.edit}
                </button>
                <button
                  type="button"
                  className="btn btn-ghost h-6 shrink-0 px-1.5 text-[10px] text-muted"
                  onClick={() => onDelete?.(item.id)}
                  disabled={busy}
                  data-envelope-delete={item.id}
                  aria-label={`${it.envelopes.remove}: ${item.name}`}
                >
                  {it.envelopes.remove}
                </button>
              </div>
              <div className="mt-1">
                <Progress
                  ratio={item.progress ?? 0}
                  tone={statusTone(item)}
                  label={`${item.name}: ${item.progress_label}`}
                />
              </div>
              <p className="mt-1 flex flex-wrap gap-x-3 gap-y-0.5 text-[10px] text-muted">
                <span>
                  {it.envelopes.by} {formatDate(item.target_on)}
                </span>
                <span>{monthsText(item.months_left)}</span>
                <span>
                  {it.envelopes.reservedShort}{" "}
                  <Money value={item.allocated} privacy={privacy} /> /{" "}
                  <Money value={item.target} privacy={privacy} />
                </span>
                <span>
                  {it.envelopes.monthly}{" "}
                  <Money value={item.monthly} privacy={privacy} />
                </span>
                <span data-envelope-required-text>
                  {it.envelopes.required}{" "}
                  <Money value={item.required} privacy={privacy} />
                </span>
              </p>
            </li>
          ))}
        </ul>
      )}

      {error && (
        <p role="alert" className="text-[11px] text-neg">
          {error}
        </p>
      )}

      <p className="text-[10px] text-muted" data-envelopes-rule>
        {data.rule}
      </p>

      {draft && (
        <EnvelopeForm
          draft={draft}
          busy={busy}
          onChange={onChange}
          onSave={onSave}
          onCancel={onCancel}
        />
      )}
    </div>
  );
}

/** Tavola completa con dati pronti: serve alle storie degli stati. */
export function EnvelopesPreview({
  data,
  privacy = false,
  draft,
}: {
  data: EnvelopesDto;
  privacy?: boolean;
  draft?: EnvelopeDraft;
}) {
  return (
    <Tavola
      embedded
      title={it.envelopes.title}
      question={it.envelopes.question}
      period={formatDate(data.as_of)}
    >
      <EnvelopesBody data={data} privacy={privacy} draft={draft} />
    </Tavola>
  );
}

/** FLU-10 — Salvadanai, template T1. */
export function Envelopes({ period, privacy }: ScreenProps) {
  const [data, setData] = useState<EnvelopesDto | null>(null);
  const [ready, setReady] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [draft, setDraft] = useState<EnvelopeDraft>(EMPTY_DRAFT);

  const load = useCallback(() => {
    let cancelled = false;
    void loadEnvelopes({ as_of: period.end })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setError(errorText(cause));
      })
      .finally(() => {
        if (cancelled) return;
        setReady(true);
      });
    return () => {
      cancelled = true;
    };
  }, [period.end]);

  useEffect(() => load(), [load]);

  async function submit() {
    setBusy(true);
    setError(null);
    try {
      const next = await saveEnvelope({
        id: draft.id,
        name: draft.name,
        target: draft.target,
        allocated: draft.allocated,
        monthly: draft.monthly,
        target_on: draft.target_on,
        as_of: period.end,
      });
      setData(next);
      setDraft(EMPTY_DRAFT);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : it.envelopes.saveError);
    } finally {
      setBusy(false);
    }
  }

  async function remove(id: string) {
    setBusy(true);
    setError(null);
    try {
      const next = await deleteEnvelope({ id, as_of: period.end });
      setData(next);
      setDraft((current) => (current.id === id ? EMPTY_DRAFT : current));
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : it.envelopes.deleteError);
    } finally {
      setBusy(false);
    }
  }

  function edit(item: EnvelopeDto) {
    setDraft({
      id: item.id,
      name: item.name,
      target: item.target_input,
      allocated: item.allocated_input,
      monthly: item.monthly_input,
      target_on: item.target_on_input,
    });
  }

  return (
    <Tavola
      embedded
      title={it.envelopes.title}
      question={it.envelopes.question}
      period={formatDate(data?.as_of ?? period.end)}
    >
      <div
        data-envelopes-ready={ready ? "1" : "0"}
        data-envelopes-as-of={data?.as_of ?? period.end}
        data-envelopes-count={data?.items.length ?? 0}
        data-envelopes-uncovered-count={data?.uncovered ?? 0}
        data-envelopes-coverage-label={data?.coverage_label ?? ""}
        className="max-h-[calc(100vh-290px)] overflow-auto pr-1"
        role="region"
        aria-label={it.envelopes.title}
        tabIndex={0}
      >
        {error && !data && (
          <p role="alert" className="mb-3 text-[12px] text-neg">
            {error}
          </p>
        )}
        {data && (
          <EnvelopesBody
            data={data}
            privacy={privacy}
            draft={draft}
            busy={busy}
            error={error}
            onChange={setDraft}
            onSave={() => void submit()}
            onCancel={() => setDraft(EMPTY_DRAFT)}
            onEdit={edit}
            onDelete={(id) => void remove(id)}
          />
        )}
        {!ready && !error && (
          <p className="mt-3 text-[11px] text-muted">{it.envelopes.loading}</p>
        )}
      </div>
      <footer className="ed-status">
        <span className="text-[11px] text-muted">{it.envelopes.statusNote}</span>
      </footer>
    </Tavola>
  );
}
