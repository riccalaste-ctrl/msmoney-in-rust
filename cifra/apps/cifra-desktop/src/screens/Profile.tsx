import { useEffect, useRef, useState } from "react";

import type { ScreenProps } from "../App";
import type {
  DemoBundle,
  PeriodBundle,
  ProfileDto,
  ProfileHistoryDto,
  ProfileQuestionDto,
} from "../bindings.specta";
import { Procedura } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { profileHistory, profileReport, profileSave } from "../lib/backend";
import { formatDate, formatPercentText } from "../lib/format";
import { tr } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Importo in testo con la virgola, come i fatti finanziari attesi dall'API. */
function majorText(minor: number): string {
  return (minor / 100).toFixed(2).replace(".", ",");
}

/**
 * Fatti finanziari precompilati dall'archivio, con lo stesso schema del
 * pannello MiFID: patrimonio netto, reddito annuo (somma dei mesi positivi),
 * spese annue e liquidità. I valori restano modificabili: il motore non
 * inventa mai un dato mancante e rifiuta i fatti non validi.
 */
function defaultFacts(bundle: DemoBundle, period: PeriodBundle) {
  const netWorth = Math.max(0, bundle.wealth.net_worth.net.minor);
  const annualIncome = period.analysis.monthly.reduce(
    (total, flow) => total + Math.max(0, flow.income.minor),
    0,
  );
  return {
    net_worth: majorText(netWorth),
    annual_income: majorText(annualIncome),
    annual_expenses: majorText(Math.max(0, bundle.planning.annual_expenses.minor)),
    liquidity_reserve: majorText(Math.max(0, bundle.wealth.net_worth.liquid.minor)),
  };
}

type Facts = ReturnType<typeof defaultFacts>;

/** Percentuale già formattata dal motore («63,1%»), riallineata alla lingua. */
function serverPercent(text: string): string {
  return formatPercentText(text);
}

/**
 * Fascia di volatilità del motore («13,0%–17,0%»): ogni estremo è riallineato
 * alla lingua; il testo «oltre 22,0%» resta com'è, come le frasi del motore.
 */
function serverBand(text: string): string {
  if (!text.includes("–")) return text;
  return text
    .split("–")
    .map((part) => formatPercentText(part))
    .join("–");
}

function volatilityStateLabel(state: string): string {
  if (state === "in_fascia") return tr("In fascia");
  if (state === "sopra_fascia") return tr("Sopra la fascia");
  if (state === "sotto_fascia") return tr("Sotto la fascia");
  return tr("Non calcolabile");
}

function allocationStateLabel(state: string): string {
  if (state === "in_linea") return tr("In linea");
  if (state === "sopra") return tr("Sopra il target");
  if (state === "sotto") return tr("Sotto il target");
  if (state === "molto_sopra") return tr("Molto sopra il target");
  if (state === "molto_sotto") return tr("Molto sotto il target");
  return tr("Non calcolabile");
}

function outcomeLabel(outcome: string): string {
  if (outcome === "coerente") return tr("Coerente");
  if (outcome === "scostamenti") return tr("Scostamenti");
  return tr("Non verificabile");
}

/** Raggruppa le domande per dimensione, nell'ordine del questionario. */
function dimensionGroups(questions: ProfileQuestionDto[]) {
  const groups: { key: string; label: string; questions: ProfileQuestionDto[] }[] = [];
  for (const question of questions) {
    const group = groups.find((entry) => entry.key === question.dimension);
    if (group) group.questions.push(question);
    else groups.push({ key: question.dimension, label: question.dimension_label, questions: [question] });
  }
  return groups;
}

/**
 * INV-11 — Profilo investitore, template T6.
 *
 * Il questionario si compila passo dopo passo (un passo per i fatti
 * finanziari, uno per dimensione) e i punteggi, il livello e la coerenza si
 * mostrano solo dopo il calcolo, mai prima. Testi delle domande e opzioni
 * arrivano dal motore: l'interfaccia li rende, non li hard-coda e non
 * calcola nulla.
 *
 * Le domande si ottengono con una prima chiamata al motore: l'API richiede
 * risposte complete, quindi la prima richiesta usa risposte segnaposto
 * (tutte opzione 0) solo per leggere il questionario. I punteggi di quella
 * chiamata non vengono mai mostrati: il profilo si calcola solo quando
 * l'utente compila e preme «Calcola il profilo».
 */
export function Profile({
  bundle,
  period,
  privacy,
}: Pick<ScreenProps, "bundle" | "period" | "privacy">) {
  const asOf = period.end;
  const initialFacts = useRef<Facts | null>(null);
  if (initialFacts.current === null) {
    initialFacts.current = defaultFacts(bundle, period);
  }
  const [facts, setFacts] = useState<Facts>(initialFacts.current);
  const factsRef = useRef(facts);
  factsRef.current = facts;
  const [answers, setAnswers] = useState<Record<string, number>>({});
  const [questions, setQuestions] = useState<ProfileQuestionDto[] | null>(null);
  const [version, setVersion] = useState(1);
  const [questionsBusy, setQuestionsBusy] = useState(false);
  const [questionsError, setQuestionsError] = useState<string | null>(null);
  const [notes, setNotes] = useState<{ rule: string; disclaimer: string } | null>(null);
  const [step, setStep] = useState(0);
  const [result, setResult] = useState<ProfileDto | null>(null);
  const [calculating, setCalculating] = useState(false);
  const [calcError, setCalcError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [savedOn, setSavedOn] = useState<string | null>(null);
  const [history, setHistory] = useState<ProfileHistoryDto | null>(null);
  const [historyError, setHistoryError] = useState<string | null>(null);

  const groups = questions ? dimensionGroups(questions) : [];
  const currentGroup = step > 0 ? groups[step - 1] : undefined;
  const steps = [tr("Dati finanziari"), ...groups.map((group) => group.label)];
  const answeredCount = questions
    ? questions.filter((question) => answers[question.id] !== undefined).length
    : 0;
  const allAnswered = questions !== null && answeredCount === questions.length;

  const loadQuestions = (requestFacts: Facts) => {
    setQuestionsBusy(true);
    setQuestionsError(null);
    const placeholder = {
      as_of: asOf,
      questionnaire_version: 1,
      net_worth: requestFacts.net_worth,
      annual_income: requestFacts.annual_income,
      annual_expenses: requestFacts.annual_expenses,
      liquidity_reserve: requestFacts.liquidity_reserve,
      answers: Array.from({ length: 12 }, (_, index) => ({
        question_id: `q${String(index + 1).padStart(2, "0")}`,
        option_index: 0,
      })),
    };
    void profileReport(placeholder)
      .then((dto) => {
        setQuestions(dto.questions);
        setVersion(dto.questionnaire_version);
        setNotes({ rule: dto.rule, disclaimer: dto.disclaimer });
      })
      .catch((cause: unknown) => {
        setQuestions(null);
        setQuestionsError(errorText(cause));
      })
      .finally(() => setQuestionsBusy(false));
  };

  const loadHistory = () => {
    setHistoryError(null);
    void profileHistory({ as_of: asOf })
      .then((dto) => setHistory(dto))
      .catch((cause: unknown) => {
        setHistory(null);
        setHistoryError(errorText(cause));
      });
  };

  useEffect(() => {
    loadQuestions(factsRef.current);
    loadHistory();
    // Una sola volta all'apertura: i fatti restano quelli modificati dall'utente.
  }, []);

  const buildRequest = () => ({
    as_of: asOf,
    questionnaire_version: version,
    net_worth: facts.net_worth,
    annual_income: facts.annual_income,
    annual_expenses: facts.annual_expenses,
    liquidity_reserve: facts.liquidity_reserve,
    answers: (questions ?? []).map((question) => ({
      question_id: question.id,
      option_index: answers[question.id] ?? 0,
    })),
  });

  const advance = () => {
    if (step === 0 && questions === null) {
      loadQuestions(factsRef.current);
      return;
    }
    setStep((value) => Math.min(steps.length - 1, value + 1));
  };

  const calculate = () => {
    if (!allAnswered) return;
    setCalculating(true);
    setCalcError(null);
    void profileReport(buildRequest())
      .then((dto) => {
        setResult(dto);
        setNotes({ rule: dto.rule, disclaimer: dto.disclaimer });
        setSavedOn(null);
        setSaveError(null);
      })
      .catch((cause: unknown) => setCalcError(errorText(cause)))
      .finally(() => setCalculating(false));
  };

  const save = () => {
    if (!result || !allAnswered) return;
    setSaving(true);
    setSaveError(null);
    void profileSave(buildRequest())
      .then((dto) => {
        setResult(dto);
        setSavedOn(dto.as_of);
        loadHistory();
      })
      .catch((cause: unknown) => setSaveError(errorText(cause)))
      .finally(() => setSaving(false));
  };

  const reassess = () => {
    setResult(null);
    setSavedOn(null);
    setSaveError(null);
    setCalcError(null);
    setStep(0);
  };

  const setFact = (key: keyof Facts) => (value: string) =>
    setFacts((current) => ({ ...current, [key]: value }));

  return (
    <div
      data-profile-ready={questions !== null ? "1" : "0"}
      data-profile-busy={questionsBusy || calculating || saving ? "1" : "0"}
      data-profile-as-of={result?.as_of ?? asOf}
      data-profile-version={version}
      data-profile-step={step}
      data-profile-steps={steps.length}
      data-profile-answered={answeredCount}
      data-profile-questions={questions?.length ?? 0}
      data-profile-calculated={result ? "1" : "0"}
    >
      {result === null ? (
        <Procedura
          embedded
          title={tr("Profilo investitore")}
          question={tr("Che investitore sono, e il mio portafoglio gli somiglia?")}
          steps={steps}
          current={step}
          onBack={() => setStep((value) => Math.max(0, value - 1))}
          onContinue={advance}
        >
          {step === 0 && (
            <FactsForm
              facts={facts}
              onFact={setFact}
              busy={questionsBusy}
              error={questionsError}
              onRetry={() => loadQuestions(factsRef.current)}
            />
          )}
          {step > 0 && currentGroup && (
            <QuestionGroup
              group={currentGroup}
                answers={answers}
                onAnswer={(questionId, optionIndex) =>
                  setAnswers((current) => ({ ...current, [questionId]: optionIndex }))
                }
                isLast={step === steps.length - 1}
                allAnswered={allAnswered}
                calculating={calculating}
                calcError={calcError}
                onCalculate={calculate}
              />
            )}
        </Procedura>
      ) : (
        <ProfileView
          data={result}
          history={history}
          historyError={historyError}
          onHistoryRetry={loadHistory}
          privacy={privacy}
          saving={saving}
          saveError={saveError}
          savedOn={savedOn}
          onSave={save}
          onReassess={reassess}
        />
      )}
      {result === null && notes && (
        <p className="mt-4 text-[11px] leading-relaxed text-muted" data-profile-disclaimer="1">
          {notes.disclaimer}
        </p>
      )}
      {result === null && (
        <HistorySection history={history} error={historyError} onRetry={loadHistory} />
      )}
    </div>
  );
}

function FactsForm({
  facts,
  onFact,
  busy,
  error,
  onRetry,
}: {
  facts: Facts;
  onFact: (key: keyof Facts) => (value: string) => void;
  busy: boolean;
  error: string | null;
  onRetry: () => void;
}) {
  return (
    <div className="grid gap-4" data-profile-facts="1">
      <p className="text-[12px] leading-relaxed text-muted">
        {tr(
          "I fatti finanziari sono precompilati dall'archivio e si possono modificare. Servono al calcolo del profilo: senza di essi il questionario non parte.",
        )}
      </p>
      <div className="grid gap-3 md:grid-cols-2">
        <label>
          <span className="label">{tr("Patrimonio netto")} €</span>
          <input
            className="field mt-1 h-8 w-full text-[12px]"
            value={facts.net_worth}
            onChange={(event) => onFact("net_worth")(event.target.value)}
            inputMode="decimal"
            aria-label={tr("Patrimonio netto")}
            data-profile-fact="net_worth"
          />
        </label>
        <label>
          <span className="label">{tr("Reddito annuo")} €</span>
          <input
            className="field mt-1 h-8 w-full text-[12px]"
            value={facts.annual_income}
            onChange={(event) => onFact("annual_income")(event.target.value)}
            inputMode="decimal"
            aria-label={tr("Reddito annuo")}
            data-profile-fact="annual_income"
          />
        </label>
        <label>
          <span className="label">{tr("Spese annue")} €</span>
          <input
            className="field mt-1 h-8 w-full text-[12px]"
            value={facts.annual_expenses}
            onChange={(event) => onFact("annual_expenses")(event.target.value)}
            inputMode="decimal"
            aria-label={tr("Spese annue")}
            data-profile-fact="annual_expenses"
          />
        </label>
        <label>
          <span className="label">{tr("Riserva di liquidità")} €</span>
          <input
            className="field mt-1 h-8 w-full text-[12px]"
            value={facts.liquidity_reserve}
            onChange={(event) => onFact("liquidity_reserve")(event.target.value)}
            inputMode="decimal"
            aria-label={tr("Riserva di liquidità")}
            data-profile-fact="liquidity_reserve"
          />
        </label>
      </div>
      {busy && (
        <p className="text-[12px] text-muted" data-profile-loading="1">
          {tr("Caricamento del questionario…")}
        </p>
      )}
      {error && (
        <div role="alert" className="grid gap-2 text-[12px] text-neg">
          <span>{tr("Questionario non caricato: {message}", { message: error })}</span>
          <button type="button" className="btn h-7 w-fit text-[11px]" onClick={onRetry} data-profile-retry>
            {tr("Riprova")}
          </button>
        </div>
      )}
    </div>
  );
}

function QuestionGroup({
  group,
  answers,
  onAnswer,
  isLast,
  allAnswered,
  calculating,
  calcError,
  onCalculate,
}: {
  group: { key: string; label: string; questions: ProfileQuestionDto[] };
  answers: Record<string, number>;
  onAnswer: (questionId: string, optionIndex: number) => void;
  isLast: boolean;
  allAnswered: boolean;
  calculating: boolean;
  calcError: string | null;
  onCalculate: () => void;
}) {
  return (
    <div className="grid gap-5" data-profile-group={group.key}>
      {group.questions.map((question) => (
        <fieldset key={question.id} data-profile-question={question.id} data-profile-answer={answers[question.id] ?? ""}>
          <legend className="text-[13px] font-medium leading-relaxed">{question.text}</legend>
          <div className="mt-2 grid gap-2" role="radiogroup" aria-label={question.text}>
            {question.options.map((option, index) => (
              <label key={index} className="flex items-start gap-2 text-[12px] leading-relaxed">
                <input
                  type="radio"
                  name={question.id}
                  value={index}
                  checked={answers[question.id] === index}
                  onChange={() => onAnswer(question.id, index)}
                  className="mt-0.5"
                  data-profile-option={`${question.id}:${index}`}
                />
                <span>{option.text}</span>
              </label>
            ))}
          </div>
        </fieldset>
      ))}
      {isLast && (
        <div className="grid gap-2">
          <button
            type="button"
            className="btn h-8 w-fit text-[12px]"
            disabled={!allAnswered || calculating}
            onClick={onCalculate}
            data-profile-calculate
          >
            {calculating ? tr("Calcolo del profilo…") : tr("Calcola il profilo")}
          </button>
          {!allAnswered && (
            <p className="text-[11px] text-muted" data-profile-incomplete="1">
              {tr("Rispondi a tutte le domande per calcolare il profilo.")}
            </p>
          )}
          {calcError && (
            <p role="alert" className="text-[12px] text-neg" data-profile-calc-error="1">
              {tr("Profilo non calcolato: {message}", { message: calcError })}
            </p>
          )}
        </div>
      )}
    </div>
  );
}

function HistorySection({
  history,
  error,
  onRetry,
}: {
  history: ProfileHistoryDto | null;
  error: string | null;
  onRetry: () => void;
}) {
  return (
    <section
      aria-label={tr("Storico del profilo")}
      className="mt-6 grid gap-2 border-t border-line pt-4"
      data-profile-history="1"
      data-profile-history-count={history?.responses.length ?? 0}
      data-profile-next-review={history?.next_review_on ?? ""}
      data-profile-review-due={history?.review_due ? "1" : "0"}
    >
      <h2 className="text-[14px] font-560">{tr("Storico del profilo")}</h2>
      {error && (
        <div role="alert" className="grid gap-2 text-[12px] text-neg">
          <span>{tr("Storico non caricato: {message}", { message: error })}</span>
          <button
            type="button"
            className="btn h-7 w-fit text-[11px]"
            onClick={onRetry}
            data-profile-history-retry
          >
            {tr("Riprova")}
          </button>
        </div>
      )}
      {history && history.review_due && history.next_review_on && (
        <p role="status" className="text-[12px] text-warn" data-profile-review-reminder="1">
          {tr("È ora di rivalutare il profilo: la prossima revisione era il {date}.", {
            date: formatDate(history.next_review_on),
          })}
        </p>
      )}
      {history && history.next_review_on && !history.review_due && (
        <p className="text-[12px] text-muted" data-profile-next-review-note="1">
          {tr("Prossima revisione il {date}.", { date: formatDate(history.next_review_on) })}
        </p>
      )}
      {history && history.responses.length === 0 && (
        <p className="text-[12px] text-muted" data-profile-history-empty="1">
          {tr("Nessuna compilazione salvata.")}
        </p>
      )}
      {history && history.responses.length > 0 && (
        <ul className="grid gap-1 text-[12px]">
          {history.responses.map((response) => (
            <li
              key={response.id}
              className="flex flex-wrap gap-x-3 gap-y-0.5"
              data-profile-history-row={response.completed_on}
              data-profile-history-level={response.profile_level}
              data-profile-history-label={response.profile_label}
              data-profile-history-version={response.questionnaire_version}
            >
              <span className="tnum">{formatDate(response.completed_on)}</span>
              <span>
                {tr("Livello {level}", { level: response.profile_level })} · {response.profile_label}
              </span>
              <span className="text-muted">
                {tr("Questionario v{version}", { version: response.questionnaire_version })}
              </span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function ProfileView({
  data,
  history,
  historyError,
  onHistoryRetry,
  privacy,
  saving,
  saveError,
  savedOn,
  onSave,
  onReassess,
}: {
  data: ProfileDto;
  history: ProfileHistoryDto | null;
  historyError: string | null;
  onHistoryRetry: () => void;
  privacy: boolean;
  saving: boolean;
  saveError: string | null;
  savedOn: string | null;
  onSave: () => void;
  onReassess: () => void;
}) {
  const equityRow = data.target_allocation.find((row) => row.label === "Azioni");
  return (
    <div
      className="grid content-start gap-5"
      data-profile-level={data.profile_level}
      data-profile-label={data.profile_label}
      data-profile-band={data.volatility_band}
      data-profile-volatility-state={data.coherence.volatility_state}
      data-profile-volatility={data.coherence.volatility ?? ""}
      data-profile-allocation-state={data.coherence.allocation_state}
      data-profile-equity-weight={data.coherence.equity_weight ?? ""}
      data-profile-equity-target={data.coherence.equity_target}
      data-profile-equity-drift={data.coherence.equity_drift ?? ""}
      data-profile-outcome={data.coherence.outcome}
      data-profile-saved={savedOn ?? ""}
    >
      <div>
        <p className="text-[12px] text-muted">
          {formatDate(data.as_of)} · {tr("Questionario v{version}", { version: data.questionnaire_version })}
        </p>
        <h1 className="mt-1 font-serif text-[32px] font-medium leading-[1.15] tracking-tight">
          {tr("Profilo investitore")}
        </h1>
        <p className="ed-question mt-1">
          {tr("Che investitore sono, e il mio portafoglio gli somiglia?")}
        </p>
      </div>

      <section aria-label={tr("Il tuo profilo")} className="grid gap-3 border-b border-line pb-4">
        <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
          <div>
            <span className="label">{tr("Livello")}</span>
            <span className="tnum mt-1 block font-serif text-[28px] leading-none">
              {data.profile_level} / 7
            </span>
          </div>
          <div>
            <span className="label">{tr("Profilo")}</span>
            <span className="mt-1 block font-serif text-[28px] leading-none">{data.profile_label}</span>
          </div>
          <div>
            <span className="label">{tr("Fascia di volatilità")}</span>
            <span className="tnum mt-1 block text-[16px] leading-snug" data-profile-band-text="1">
              {serverBand(data.volatility_band)}
            </span>
            <span className="mt-1 block text-[11px] text-muted">
              {tr("Assunzione del motore, non SRI del KID.")}
            </span>
          </div>
          <div>
            <span className="label">{tr("Punteggio cliente")}</span>
            <span className="tnum mt-1 block text-[16px] leading-snug" data-profile-client-score={data.client_score_raw}>
              {data.client_score_raw}
            </span>
            <span className="mt-1 block text-[11px] text-muted">
              {tr("Minimo fra le componenti sotto.")}
            </span>
          </div>
        </div>
        <dl className="grid grid-cols-2 gap-x-6 gap-y-2 text-[12px] md:grid-cols-3">
          <div>
            <dt className="label">{tr("Obiettivo")}</dt>
            <dd className="mt-0.5" data-profile-objective={data.objective_label}>
              {data.objective_label} · {tr("tetto {cap}", { cap: data.objective_cap })}
            </dd>
          </div>
          <div>
            <dt className="label">{tr("Livello di conoscenza")}</dt>
            <dd className="tnum mt-0.5" data-profile-knowledge-level={data.knowledge_level}>
              {data.knowledge_level} / 4
            </dd>
          </div>
        </dl>
      </section>

      <section aria-label={tr("Punteggi per dimensione")} className="grid gap-2 border-b border-line pb-4">
        <h2 className="text-[14px] font-560">{tr("Punteggi per dimensione")}</h2>
        <div
          className="overflow-auto"
          role="region"
          aria-label={tr("Punteggi per dimensione")}
          tabIndex={0}
        >
          <table className="grid" aria-label={tr("Punteggi per dimensione")}>
            <caption className="sr-only">{tr("Punteggi per dimensione")}</caption>
            <thead>
              <tr>
                <th className="text-left">{tr("Dimensione")}</th>
                <th className="text-right">{tr("Punti")}</th>
                <th className="text-right">{tr("Punteggio")}</th>
              </tr>
            </thead>
            <tbody>
              {data.dimensions.map((dimension) => (
                <tr
                  key={dimension.key}
                  data-profile-dimension={dimension.key}
                  data-profile-dimension-score={dimension.score}
                  data-profile-dimension-points={dimension.points}
                  data-profile-dimension-max={dimension.max_points}
                >
                  <th scope="row" className="text-left font-normal">
                    {dimension.label}
                  </th>
                  <td className="tnum text-right text-[12px]">
                    {dimension.points} / {dimension.max_points}
                  </td>
                  <td className="tnum text-right text-[12px]">
                    {dimension.score} / 7
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <p className="text-[11px] text-muted">
          {tr("Autovalutazione descrittiva: il livello del profilo è il minimo fra le componenti del motore, non la media di questi punteggi.")}
        </p>
      </section>

      <section aria-label={tr("Coerenza con il portafoglio")} className="grid gap-3 border-b border-line pb-4">
        <h2 className="text-[14px] font-560">{tr("Coerenza con il portafoglio")}</h2>
        <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
          <div>
            <dt className="label">{tr("Volatilità effettiva")}</dt>
            <dd className="tnum mt-0.5">
              {data.coherence.volatility ? serverPercent(data.coherence.volatility) : "—"}
            </dd>
            <dd className="mt-0.5 text-muted">{volatilityStateLabel(data.coherence.volatility_state)}</dd>
          </div>
          <div>
            <dt className="label">{tr("Fascia del profilo")}</dt>
            <dd className="tnum mt-0.5">{serverBand(data.coherence.volatility_band)}</dd>
          </div>
          <div>
            <dt className="label">{tr("Peso azionario effettivo")}</dt>
            <dd className="tnum mt-0.5">
              {data.coherence.equity_weight ? serverPercent(data.coherence.equity_weight) : "—"}
            </dd>
            <dd className="mt-0.5 text-muted">{allocationStateLabel(data.coherence.allocation_state)}</dd>
          </div>
          <div>
            <dt className="label">{tr("Peso azionario target")}</dt>
            <dd className="tnum mt-0.5">{serverPercent(data.coherence.equity_target)}</dd>
          </div>
          <div>
            <dt className="label">{tr("Scostamento")}</dt>
            <dd className="tnum mt-0.5">
              {data.coherence.equity_drift ? serverPercent(data.coherence.equity_drift) : "—"}
            </dd>
          </div>
          <div>
            <dt className="label">{tr("Esito complessivo")}</dt>
            <dd className="mt-0.5">{outcomeLabel(data.coherence.outcome)}</dd>
          </div>
        </dl>
        <p className="text-[12px] leading-relaxed text-muted" data-profile-volatility-text="1">
          {data.coherence.volatility_text}
        </p>
        <p className="text-[12px] leading-relaxed" data-profile-coherence-text="1">
          {data.coherence.text}
        </p>
      </section>

      <section aria-label={tr("Allocazione target")} className="grid gap-2 border-b border-line pb-4">
        <h2 className="text-[14px] font-560">{tr("Allocazione target")}</h2>
        <div
          className="overflow-auto"
          role="region"
          aria-label={tr("Allocazione target")}
          tabIndex={0}
        >
          <table className="grid" aria-label={tr("Allocazione target")}>
            <caption className="sr-only">{tr("Allocazione target")}</caption>
            <thead>
              <tr>
                <th className="text-left">{tr("Classe")}</th>
                <th className="text-right">{tr("Valore attuale")}</th>
                <th className="text-right">{tr("Peso target")}</th>
                <th className="text-right">{tr("Valore target")}</th>
                <th className="text-right">{tr("Scostamento")}</th>
              </tr>
            </thead>
            <tbody>
              {data.target_allocation.map((row) => (
                <tr
                  key={row.label}
                  data-profile-allocation-row={row.label}
                  data-profile-allocation-target={row.target_weight}
                  data-profile-allocation-current-minor={row.current_value.minor}
                  data-profile-allocation-target-minor={row.target_value.minor}
                  data-profile-allocation-drift={row.drift}
                >
                  <th scope="row" className="text-left font-normal">
                    {row.label}
                  </th>
                  <td className="tnum text-right text-[12px]">
                    <Money value={row.current_value} privacy={privacy} />
                  </td>
                  <td className="tnum text-right text-[12px]">{serverPercent(row.target_weight)}</td>
                  <td className="tnum text-right text-[12px]">
                    <Money value={row.target_value} privacy={privacy} />
                  </td>
                  <td className="tnum text-right text-[12px]">{serverPercent(row.drift)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {/*
          Osservazione del verbale INV-11: la riga Azioni espone due volte lo
          stesso rapporto con formattazioni diverse — `coherence.equity_weight`
          («63,1 %», arrotondato) e `current_weight` («63,0 %», troncato). La
          tavola non mostra `current_weight`: il peso azionario effettivo
          compare una sola volta, nella sezione Coerenza.
        */}
        {equityRow && (
          <p className="text-[11px] text-muted">
            {tr("Il peso azionario effettivo è quello della sezione Coerenza.")}
          </p>
        )}
      </section>

      <section aria-label={tr("Componenti del punteggio")} className="grid gap-2 border-b border-line pb-4">
        <h2 className="text-[14px] font-560">{tr("Componenti del punteggio")}</h2>
        <div
          className="overflow-auto"
          role="region"
          aria-label={tr("Componenti del punteggio")}
          tabIndex={0}
        >
          <table className="grid" aria-label={tr("Componenti del punteggio")}>
            <caption className="sr-only">{tr("Componenti del punteggio")}</caption>
            <thead>
              <tr>
                <th className="text-left">{tr("Componente")}</th>
                <th className="text-right">{tr("Punteggio")}</th>
                <th className="text-left">{tr("Dettaglio")}</th>
              </tr>
            </thead>
            <tbody>
              {data.client_components.map((component) => (
                <tr
                  key={component.key}
                  data-profile-component={component.key}
                  data-profile-component-score={component.score}
                >
                  <th scope="row" className="text-left font-normal">
                    {component.label}
                  </th>
                  <td className="tnum text-right text-[12px]">{component.score} / 7</td>
                  {/*
                    Il dettaglio è testo libero del motore e può contenere
                    importi («95.430,76 € su patrimonio netto …»): in Privacy
                    Mode si oscura per intero, come gli altri valori del motore.
                  */}
                  <td className="text-left text-[12px] text-muted">
                    {privacy ? "•••••" : component.detail}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <section aria-label={tr("Perdita e liquidità")} className="grid gap-2 border-b border-line pb-4">
        <h2 className="text-[14px] font-560">{tr("Perdita e liquidità")}</h2>
        <dl className="grid grid-cols-2 gap-x-6 gap-y-2 text-[12px] md:grid-cols-4">
          <div>
            <dt className="label">{tr("Perdita teorica massima")}</dt>
            <dd className="mt-0.5" data-profile-max-loss-minor={data.max_theoretical_loss ? data.max_theoretical_loss.minor : ""}>
              {data.max_theoretical_loss ? (
                <Money value={data.max_theoretical_loss} privacy={privacy} />
              ) : (
                "—"
              )}
            </dd>
            {data.max_loss_ratio && (
              <dd className="tnum mt-0.5 text-muted" data-profile-max-loss-ratio={data.max_loss_ratio}>
                {serverPercent(data.max_loss_ratio)}
              </dd>
            )}
          </div>
          <div>
            <dt className="label">{tr("Perdita sopportabile")}</dt>
            <dd className="mt-0.5" data-profile-loss-capacity-minor={data.loss_capacity.minor}>
              <Money value={data.loss_capacity} privacy={privacy} />
            </dd>
          </div>
          <div>
            <dt className="label">{tr("Mesi di liquidità")}</dt>
            <dd className="tnum mt-0.5" data-profile-liquidity-months={data.liquidity_months ?? ""}>
              {data.liquidity_months ?? "—"}
            </dd>
          </div>
        </dl>
      </section>

      <div className="flex flex-wrap items-center gap-2">
        <button
          type="button"
          className="btn h-8 text-[12px]"
          disabled={saving}
          onClick={onSave}
          data-profile-save
        >
          {saving ? tr("Salvataggio…") : tr("Salva")}
        </button>
        <button type="button" className="btn h-8 text-[12px]" onClick={onReassess} data-profile-reassess>
          {tr("Rivaluta")}
        </button>
        {savedOn && (
          <span className="text-[12px] text-pos" data-profile-saved-note="1">
            {tr("Profilo salvato il {date}.", { date: formatDate(savedOn) })}
          </span>
        )}
        {saveError && (
          <span role="alert" className="text-[12px] text-neg" data-profile-save-error="1">
            {tr("Salvataggio non riuscito: {message}", { message: saveError })}
          </span>
        )}
      </div>

      <section
        aria-label={tr("Come si calcola il profilo")}
        className="grid gap-3 border-t border-line pt-4"
      >
        <div>
          <h2 className="label">{tr("Regola")}</h2>
          <p className="mt-1 text-[11px] leading-relaxed text-muted" data-profile-rule="1">
            {data.rule}
          </p>
        </div>
        <div>
          <h2 className="label">{tr("Ipotesi")}</h2>
          <ul className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted" data-profile-assumptions="1">
            {data.assumptions.map((assumption) => (
              <li key={assumption}>{assumption}</li>
            ))}
          </ul>
        </div>
        {data.missing.length > 0 && (
          <div data-profile-missing="1">
            <h2 className="label">{tr("Dati mancanti")}</h2>
            <ul className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted">
              {data.missing.map((line) => (
                <li key={line}>{line}</li>
              ))}
            </ul>
          </div>
        )}
        <p className="text-[11px] leading-relaxed text-muted" data-profile-disclaimer="1">
          {data.disclaimer}
        </p>
      </section>

      <HistorySection history={history} error={historyError} onRetry={onHistoryRetry} />
    </div>
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function ProfilePreview({
  data,
  history = null,
  privacy = false,
}: {
  data: ProfileDto;
  history?: ProfileHistoryDto | null;
  privacy?: boolean;
}) {
  return (
    <ProfileView
      data={data}
      // In anteprima `null` significa «nessuna compilazione», non «in
      // caricamento»: lo storico vuoto si mostra come tale.
      history={history ?? { latest: null, responses: [], next_review_on: null, review_due: false }}
      historyError={null}
      onHistoryRetry={() => undefined}
      privacy={privacy}
      saving={false}
      saveError={null}
      savedOn={null}
      onSave={() => undefined}
      onReassess={() => undefined}
    />
  );
}
