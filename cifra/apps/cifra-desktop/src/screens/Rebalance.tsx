import { useEffect, useRef, useState } from "react";

import type { ScreenProps } from "../App";
import type { RebalanceDto, RebalanceLineDto } from "../bindings.specta";
import { Simulatore } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { rebalanceReport, rebalanceTargetsSet } from "../lib/backend";
import {
  formatDate,
  formatNumber,
  formatPercent,
  parseLocalizedNumber,
} from "../lib/format";
import { tr } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Peso grezzo del motore (frazione 0–1) in percento con due decimali. */
function weightText(text: string): string {
  const value = Number(text);
  return Number.isFinite(value) ? formatPercent(value, undefined, 2) : "—";
}

/** Scostamento in punti del motore (frazione) in punti percentuali con segno. */
function pointsText(text: string): string {
  const value = Number(text);
  if (!Number.isFinite(value)) return "—";
  const points = formatNumber(value * 100, undefined, 2);
  return value > 0 ? `+${points} pp` : `${points} pp`;
}

/** Peso salvato del motore (frazione) in percento da mostrare nel campo. */
function weightToPercent(text: string): string {
  const value = Number(text);
  return Number.isFinite(value) ? formatNumber(value * 100, undefined, 2) : "";
}

/** Riga del modulo target: peso digitato in percento («60» = 60 %). */
export interface TargetRow {
  label: string;
  weight: string;
  orphan: boolean;
}

/**
 * Righe del modulo target dal report: prima le classi del portafoglio (con
 * il peso salvato se c'è, altrimenti vuoto = 0), poi i target orfani, cioè
 * salvati per classi non più presenti (valore attuale 0, dichiarati tali e
 * mai corretti in silenzio).
 */
export function targetsFromDto(data: RebalanceDto): TargetRow[] {
  const saved = new Map(data.targets.map((target) => [target.label, target.weight]));
  const rows: TargetRow[] = data.available_classes.map((label) => ({
    label,
    weight: saved.has(label) ? weightToPercent(saved.get(label) ?? "") : "",
    orphan: false,
  }));
  for (const target of data.targets) {
    if (!data.available_classes.includes(target.label)) {
      rows.push({ label: target.label, weight: weightToPercent(target.weight), orphan: true });
    }
  }
  return rows;
}

/**
 * Normalizza il versamento digitato nel testo atteso dall'API («0» se
 * vuoto); restituisce il messaggio d'errore se non è un importo valido.
 * Nessun calcolo finanziario qui: solo normalizzazione dell'input.
 */
function toContribution(contribution: string): { contribution: string } | string {
  const trimmed = contribution.trim();
  if (trimmed === "") return { contribution: "0" };
  const amount = parseLocalizedNumber(trimmed);
  if (amount === null || amount < 0) {
    return tr("Il versamento deve essere un importo non negativo.");
  }
  return { contribution: String(amount) };
}

/** Percento digitato («60») in frazione per l'API («0.6»); vuoto = zero. */
function percentToFraction(weight: string): number | null {
  const trimmed = weight.trim();
  if (trimmed === "") return 0;
  const percent = parseLocalizedNumber(trimmed);
  if (percent === null) return null;
  return percent / 100;
}

/** Somma dei pesi digitati, in punti percentuali; vuoto = zero. */
function targetsSum(rows: TargetRow[]): number | null {
  let sum = 0;
  for (const row of rows) {
    const fraction = percentToFraction(row.weight);
    if (fraction === null) return null;
    sum += fraction * 100;
  }
  return sum;
}

/**
 * Valida il modulo target prima del salvataggio: ogni peso tra 0 e 100,
 * somma al 100 %. Il motore rivalida comunque e il suo errore viene
 * mostrato tale e quale. Esportata per i test statici: è solo validazione
 * dell'input, nessun calcolo finanziario.
 */
export function validateTargets(rows: TargetRow[]): string | null {
  for (const row of rows) {
    const fraction = percentToFraction(row.weight);
    if (fraction === null || fraction < 0 || fraction > 1) {
      return tr("Ogni peso target deve essere un numero tra 0 e 100.");
    }
  }
  const sum = targetsSum(rows);
  if (sum === null || Math.abs(sum - 100) > 0.01) {
    return tr("I pesi target devono sommare al 100%.");
  }
  return null;
}

/**
 * INV-10 — Ribilanciamento, template T4.
 *
 * Scostamenti per classe, quota del versamento e ribilanciamento completo
 * arrivano da `POST /api/portfolio/rebalance` (motore degli investimenti);
 * l'interfaccia formatta soltanto. Il versamento è un parametro del
 * simulatore, non un'operazione eseguita. I target sono quelli salvati
 * dall'utente, mai i suggerimenti del profilo: se mancano, la pagina chiede
 * di impostarli e non inventa nulla. Le righe con scostamento assoluto di
 * almeno 5 punti sono evidenziate, senza giudizio né raccomandazione: i
 * valori di acquisto e vendita sono il risultato del calcolo
 * «ribilanciamento completo», non un ordine.
 */
export function Rebalance({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = period.end;
  const [data, setData] = useState<RebalanceDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [formError, setFormError] = useState<string | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [savedOn, setSavedOn] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [contribution, setContribution] = useState("0");
  const [targets, setTargets] = useState<TargetRow[]>([]);
  const inputsRef = useRef({ contribution: "0" });
  inputsRef.current = { contribution };
  const targetLabelsRef = useRef<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    const request = toContribution(inputsRef.current.contribution);
    if (typeof request === "string") {
      setFormError(request);
      setBusy(false);
      setReady(true);
      return;
    }
    setBusy(true);
    void rebalanceReport({ as_of: asOf, contribution: request.contribution })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
        const labels = targetsFromDto(next)
          .map((row) => row.label)
          .join("|");
        if (targetLabelsRef.current !== labels) {
          setTargets(targetsFromDto(next));
          targetLabelsRef.current = labels;
        }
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

  const apply = () => {
    setFormError(null);
    setSavedOn(null);
    setAttempt((value) => value + 1);
  };

  const saveTargets = () => {
    const contributionRequest = toContribution(contribution);
    if (typeof contributionRequest === "string") {
      setFormError(contributionRequest);
      return;
    }
    const targetsError = validateTargets(targets);
    if (targetsError) {
      setFormError(targetsError);
      return;
    }
    setFormError(null);
    setSaving(true);
    setSaveError(null);
    void rebalanceTargetsSet({
      as_of: asOf,
      contribution: contributionRequest.contribution,
      targets: targets.map((row) => ({
        label: row.label,
        weight: String(percentToFraction(row.weight) ?? 0),
      })),
    })
      .then((next) => {
        setData(next);
        setSavedOn(next.as_of);
      })
      .catch((cause: unknown) => setSaveError(errorText(cause)))
      .finally(() => setSaving(false));
  };

  const reset = () => {
    setContribution("0");
    setFormError(null);
    setSaveError(null);
    setSavedOn(null);
    if (data) setTargets(targetsFromDto(data));
    setAttempt((value) => value + 1);
  };

  return (
    <RebalanceView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      formError={formError}
      saveError={saveError}
      saving={saving}
      savedOn={savedOn}
      asOf={asOf}
      contribution={contribution}
      targets={targets}
      onContribution={setContribution}
      onTargets={setTargets}
      onApply={apply}
      onSaveTargets={saveTargets}
      onReset={reset}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

function RebalanceLinesTable({
  lines,
  privacy,
}: {
  lines: RebalanceLineDto[];
  privacy: boolean;
}) {
  return (
    <div
      className="overflow-auto"
      role="region"
      aria-label={tr("Ribilanciamento per classe")}
      tabIndex={0}
    >
      <table className="grid" aria-label={tr("Ribilanciamento per classe")}>
        <caption className="sr-only">{tr("Ribilanciamento per classe")}</caption>
        <thead>
          <tr>
            <th className="text-left">{tr("Classe")}</th>
            <th className="text-right">{tr("Valore attuale")}</th>
            <th className="text-right">{tr("Peso attuale")}</th>
            <th className="text-right">{tr("Peso target")}</th>
            <th className="text-right">{tr("Valore target")}</th>
            <th className="text-right">{tr("Scostamento")}</th>
            <th className="text-right">{tr("Scostamento in punti")}</th>
            <th className="text-right">{tr("Quota del versamento")}</th>
            <th className="text-right">{tr("Peso dopo")}</th>
            <th className="text-right">{tr("Acquisti")}</th>
            <th className="text-right">{tr("Vendite")}</th>
          </tr>
        </thead>
        <tbody>
          {lines.map((line) => (
            <tr
              key={line.label}
              data-rebalance-line={line.label}
              data-rebalance-flagged={line.flagged ? "1" : "0"}
              data-rebalance-current-minor={line.current.minor}
              data-rebalance-current-weight={line.current_weight}
              data-rebalance-target-weight={line.target_weight}
              data-rebalance-target-minor={line.target_now.minor}
              data-rebalance-drift-minor={line.drift.minor}
              data-rebalance-drift-points={line.drift_points}
              data-rebalance-add-minor={line.add.minor}
              data-rebalance-weight-after={line.weight_after}
              data-rebalance-buy-minor={line.buy_full.minor}
              data-rebalance-sell-minor={line.sell_full.minor}
            >
              <th scope="row" className="text-left font-normal">
                {line.label}
                {line.flagged && (
                  <span
                    className="ml-2 whitespace-nowrap text-[11px] text-warn"
                    data-rebalance-flag={line.label}
                  >
                    {tr("Oltre 5 pp")}
                  </span>
                )}
              </th>
              <td className="tnum text-right text-[12px]">
                <Money value={line.current} privacy={privacy} />
              </td>
              <td className="tnum text-right text-[12px]">{weightText(line.current_weight)}</td>
              <td className="tnum text-right text-[12px]">{weightText(line.target_weight)}</td>
              <td className="tnum text-right text-[12px]">
                <Money value={line.target_now} privacy={privacy} />
              </td>
              <td className="tnum text-right text-[12px]">
                <Money value={line.drift} privacy={privacy} tone="signed" />
              </td>
              <td className="tnum whitespace-nowrap text-right text-[12px]">
                {pointsText(line.drift_points)}
              </td>
              <td className="tnum text-right text-[12px]">
                <Money value={line.add} privacy={privacy} />
              </td>
              <td className="tnum text-right text-[12px]">{weightText(line.weight_after)}</td>
              <td className="tnum text-right text-[12px]">
                <Money value={line.buy_full} privacy={privacy} />
              </td>
              <td className="tnum text-right text-[12px]">
                <Money value={line.sell_full} privacy={privacy} />
              </td>
            </tr>
          ))}
          {lines.length === 0 && (
            <tr>
              <td colSpan={11} className="text-[12px] text-muted">
                {tr("Nessuna riga di ribilanciamento.")}
              </td>
            </tr>
          )}
        </tbody>
      </table>
    </div>
  );
}

function TargetsForm({
  targets,
  saving,
  savedOn,
  saveError,
  onTargets,
  onSave,
}: {
  targets: TargetRow[];
  saving: boolean;
  savedOn: string | null;
  saveError: string | null;
  onTargets: (rows: TargetRow[]) => void;
  onSave: () => void;
}) {
  const sum = targetsSum(targets);
  const setWeight = (label: string) => (value: string) =>
    onTargets(targets.map((row) => (row.label === label ? { ...row, weight: value } : row)));
  return (
    <div className="grid gap-2" data-rebalance-targets="1">
      <h2 className="label">{tr("Target per classe")}</h2>
      {targets.length === 0 && (
        <p className="text-[11px] leading-relaxed text-muted" data-rebalance-targets-none="1">
          {tr("Nessuna classe disponibile.")}
        </p>
      )}
      {targets.map((row) => (
        <label key={row.label}>
          <span className="label">
            {row.label}
            {row.orphan && (
              <span className="ml-2 font-normal normal-case text-muted">
                {tr("Classe non presente in portafoglio.")}
              </span>
            )}
          </span>
          <span className="mt-1 flex items-center gap-1">
            <input
              className="field h-8 w-full text-[12px]"
              value={row.weight}
              onChange={(event) => setWeight(row.label)(event.target.value)}
              inputMode="decimal"
              aria-label={tr("Peso target per {label}", { label: row.label })}
              data-rebalance-target={row.label}
            />
            <span className="text-[12px] text-muted">%</span>
          </span>
        </label>
      ))}
      <p className="tnum text-[11px] text-muted" data-rebalance-targets-sum={sum ?? ""}>
        {tr("Somma dei target")}: {sum === null ? "—" : `${formatNumber(sum, undefined, 2)} %`}
      </p>
      <button
        type="button"
        className="btn h-7 w-fit text-[11px]"
        disabled={saving}
        onClick={onSave}
        data-rebalance-targets-save
      >
        {saving ? tr("Salvataggio dei target…") : tr("Salva target")}
      </button>
      {savedOn && (
        <p className="text-[11px] text-pos" data-rebalance-targets-saved-note="1">
          {tr("Target salvati il {date}.", { date: formatDate(savedOn) })}
        </p>
      )}
      {saveError && (
        <p role="alert" className="text-[11px] text-neg" data-rebalance-targets-save-error="1">
          {tr("Salvataggio non riuscito: {message}", { message: saveError })}
        </p>
      )}
    </div>
  );
}

function RebalanceView({
  data,
  privacy,
  busy,
  ready,
  error,
  formError,
  saveError,
  saving,
  savedOn,
  asOf,
  contribution,
  targets,
  onContribution,
  onTargets,
  onApply,
  onSaveTargets,
  onReset,
  onRetry,
}: {
  data: RebalanceDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  formError: string | null;
  saveError: string | null;
  saving: boolean;
  savedOn: string | null;
  asOf: string;
  contribution: string;
  targets: TargetRow[];
  onContribution: (value: string) => void;
  onTargets: (rows: TargetRow[]) => void;
  onApply: () => void;
  onSaveTargets: () => void;
  onReset: () => void;
  onRetry: () => void;
}) {
  return (
    <Simulatore
      embedded
      title={tr("Ribilanciamento")}
      question={tr("Quanto sono lontano dal mio target?")}
      date={formatDate(data?.as_of ?? asOf)}
      rules={tr("Soglia di evidenziazione 5 pp")}
      onReset={onReset}
      parameters={
        <div className="grid gap-4">
          <form
            className="grid gap-2"
            data-rebalance-form="1"
            onSubmit={(event) => {
              event.preventDefault();
              onApply();
            }}
          >
            <label>
              <span className="label">{tr("Versamento")} €</span>
              <input
                className="field mt-1 h-8 w-full text-[12px]"
                value={contribution}
                onChange={(event) => onContribution(event.target.value)}
                inputMode="decimal"
                aria-label={tr("Versamento")}
                data-rebalance-contribution
              />
            </label>
            <button type="submit" className="btn h-7 w-fit text-[11px]" data-rebalance-apply>
              {tr("Aggiorna ipotesi")}
            </button>
            {formError && (
              <p role="alert" className="text-[11px] text-neg" data-rebalance-form-error>
                {formError}
              </p>
            )}
          </form>
          <TargetsForm
            targets={targets}
            saving={saving}
            savedOn={savedOn}
            saveError={saveError}
            onTargets={onTargets}
            onSave={onSaveTargets}
          />
        </div>
      }
      margin={
        <div
          role="region"
          tabIndex={0}
          className="grid max-h-[calc(100vh-290px)] content-start gap-3 overflow-auto pr-1"
          aria-label={tr("Come si calcola il ribilanciamento")}
        >
          <div>
            <h2 className="label">{tr("Regola")}</h2>
            <p className="mt-1 text-[11px] leading-relaxed text-muted" data-rebalance-rule>
              {data?.rule ?? "—"}
            </p>
          </div>
          <div>
            <h2 className="label">{tr("Ipotesi applicate")}</h2>
            <dl className="mt-1 grid gap-1 text-[11px] leading-relaxed text-muted">
              <div className="flex justify-between gap-2">
                <dt>{tr("Valore iniziale")}</dt>
                <dd className="tnum">
                  {data ? <Money value={data.total_value} privacy={privacy} /> : "—"}
                </dd>
              </div>
              <div className="flex justify-between gap-2">
                <dt>{tr("Versamento")}</dt>
                <dd className="tnum" data-rebalance-applied-contribution={contribution}>
                  {contribution.trim() === "" ? "0 €" : `${contribution} €`}
                </dd>
              </div>
              <div className="flex justify-between gap-2">
                <dt>{tr("Soglia di evidenziazione")}</dt>
                <dd className="tnum">{"5 pp"}</dd>
              </div>
            </dl>
          </div>
          {data && data.missing.length > 0 && (
            <div data-rebalance-missing>
              <h2 className="label">{tr("Dati mancanti")}</h2>
              <ul className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted">
                {data.missing.map((line) => (
                  <li key={line}>{line}</li>
                ))}
              </ul>
            </div>
          )}
        </div>
      }
    >
      <div
        data-rebalance-ready={ready ? "1" : "0"}
        data-rebalance-busy={busy ? "1" : "0"}
        data-rebalance-as-of={data?.as_of ?? asOf}
        data-rebalance-total-minor={String(data?.total_value.minor ?? 0)}
        data-rebalance-total-after-minor={String(data?.total_after.minor ?? 0)}
        data-rebalance-contribution-minor={String(data?.contribution.minor ?? 0)}
        data-rebalance-lines={String(data?.lines.length ?? 0)}
        data-rebalance-targets-missing={data?.targets_missing ? "1" : "0"}
        data-rebalance-empty={data?.empty ? "1" : "0"}
        data-rebalance-saved={savedOn ?? ""}
        className="grid max-h-[calc(100vh-290px)] content-start gap-5 overflow-auto pr-1"
        role="region"
        aria-label={tr("Ribilanciamento")}
        tabIndex={0}
      >
        {!ready && (
          <p className="text-[12px] text-muted" data-rebalance-loading="1">
            {tr("Caricamento del ribilanciamento…")}
          </p>
        )}

        {ready && error && (
          <div role="alert" className="grid gap-2 text-[12px] text-neg">
            <span>{tr("Ribilanciamento non calcolato: {message}", { message: error })}</span>
            <button type="button" className="btn h-7 w-fit text-[11px]" onClick={onRetry}>
              {tr("Riprova")}
            </button>
          </div>
        )}

        {ready && data?.targets_missing && !error && (
          <div
            role="status"
            className="grid gap-2 text-[12px] leading-relaxed"
            data-rebalance-targets-missing-note="1"
          >
            <p>
              {tr(
                "Nessun target salvato: imposta i pesi target per classe prima di calcolare il ribilanciamento.",
              )}
            </p>
            {data.available_classes.length > 0 && (
              <p className="text-muted" data-rebalance-available-classes={data.available_classes.join("|")}>
                {tr("Classi disponibili")}: {data.available_classes.join(", ")}
              </p>
            )}
          </div>
        )}

        {ready && data?.empty && !error && (
          <p className="text-[12px] text-muted" data-rebalance-empty-note="1">
            {tr(
              "Nessuna posizione valorizzata: il ribilanciamento è calcolabile solo con un versamento e i target salvati.",
            )}
          </p>
        )}

        {ready && data && !error && !data.targets_missing && (
          <>
            <section aria-label={tr("Totali")} className="grid gap-3 border-b border-line pb-4">
              <div className="grid grid-cols-2 gap-4 md:grid-cols-3">
                <div>
                  <span className="label">{tr("Totale attuale")}</span>
                  <span
                    className="tnum mt-1 block font-serif text-[28px] leading-none"
                    data-rebalance-total={data.total_value.minor}
                  >
                    <Money value={data.total_value} privacy={privacy} />
                  </span>
                </div>
                <div>
                  <span className="label">{tr("Versamento")}</span>
                  <span
                    className="tnum mt-1 block font-serif text-[28px] leading-none"
                    data-rebalance-contribution-total={data.contribution.minor}
                  >
                    <Money value={data.contribution} privacy={privacy} />
                  </span>
                </div>
                <div>
                  <span className="label">{tr("Totale dopo il versamento")}</span>
                  <span
                    className="tnum mt-1 block font-serif text-[28px] leading-none"
                    data-rebalance-total-after={data.total_after.minor}
                  >
                    <Money value={data.total_after} privacy={privacy} />
                  </span>
                </div>
              </div>
            </section>

            <section
              aria-label={tr("Ribilanciamento per classe")}
              className="grid gap-2 border-b border-line pb-4"
            >
              <h2 className="text-[14px] font-560">{tr("Ribilanciamento per classe")}</h2>
              <RebalanceLinesTable lines={data.lines} privacy={privacy} />
            </section>

            <section
              aria-label={tr("Ribilanciamento completo")}
              className="grid gap-2"
            >
              <h2 className="text-[14px] font-560">{tr("Ribilanciamento completo")}</h2>
              <p className="text-[12px] leading-relaxed text-muted" data-rebalance-full-note="1">
                {tr(
                  "Acquisti e vendite sono il risultato del calcolo «ribilanciamento completo»: quanto comprare o vendere per tornare al target sul totale attuale.",
                )}
              </p>
            </section>
          </>
        )}
      </div>
    </Simulatore>
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function RebalancePreview({
  data,
  privacy = false,
  error = null,
}: {
  data: RebalanceDto;
  privacy?: boolean;
  /** Solo per i test statici: mostra lo stato d'errore con Riprova. */
  error?: string | null;
}) {
  return (
    <RebalanceView
      data={data}
      privacy={privacy}
      busy={false}
      ready
      error={error}
      formError={null}
      saveError={null}
      saving={false}
      savedOn={null}
      asOf={data.as_of}
      contribution={String(data.contribution.minor / 100)}
      targets={targetsFromDto(data)}
      onContribution={() => undefined}
      onTargets={() => undefined}
      onApply={() => undefined}
      onSaveTargets={() => undefined}
      onReset={() => undefined}
      onRetry={() => undefined}
    />
  );
}
