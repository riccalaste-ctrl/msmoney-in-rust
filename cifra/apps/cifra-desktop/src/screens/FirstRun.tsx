import { useState } from "react";

import { Procedura } from "../components/EditorialTemplates";
import { Icon } from "../components/Icons";
import { tr } from "../lib/i18n";

/**
 * GLO-7 — Primo avvio (template T6 `Procedura`).
 *
 * La chiave di recupero nasce con l'archivio: per questo il passo della chiave
 * viene subito dopo la password, che è ciò che sigilla il file. Valuta base e
 * primo conto si applicano alla fine, sull'archivio appena creato.
 */

export interface FirstRunStartInput {
  folder: string;
  password: string;
}

export interface FirstRunStartResult {
  recoveryKey: string;
  dataDir: string;
}

export interface FirstRunFinishInput {
  baseCurrency: string;
  accountName: string;
  accountKind: string;
}

export interface FirstRunProps {
  /** Cartella proposta dal sistema (in anteprima web è solo un esempio). */
  defaultFolder: string;
  /**
   * Sul telefono la cartella è fissa (cartella privata dell'app): il passo
   * "Cartella dati" non compare e la chiave si crea direttamente lì.
   */
  mobile?: boolean;
  /** Valute offerte dal motore; senza elenco resta l'euro. */
  currencies?: string[];
  onStart: (input: FirstRunStartInput) => Promise<FirstRunStartResult>;
  onFinish: (input: FirstRunFinishInput) => Promise<void>;
  /** Solo per storie e test: passo iniziale e chiave già mostrata. */
  initialStep?: number;
  initialRecoveryKey?: string;
}

const FALLBACK_CURRENCIES = ["EUR", "USD", "GBP", "CHF"];

const ACCOUNT_KINDS = [
  { value: "asset", label: "Conto corrente o liquidità" },
  { value: "liability", label: "Carta di credito o debito" },
  { value: "security_holding", label: "Conto titoli" },
];

export function FirstRun({
  defaultFolder,
  mobile = false,
  currencies,
  onStart,
  onFinish,
  initialStep = 0,
  initialRecoveryKey = "",
}: FirstRunProps) {
  const steps = mobile
    ? [tr("Password"), tr("Chiave di recupero"), tr("Valuta base"), tr("Primo conto")]
    : [
        tr("Cartella dati"),
        tr("Password"),
        tr("Chiave di recupero"),
        tr("Valuta base"),
        tr("Primo conto"),
      ];
  // I numeri interni restano 0-4 (0 = cartella); sul telefono il primo passo
  // utile è la password (1) e l'indice mostrato è step - 1.
  const firstStep = mobile ? 1 : 0;
  const [step, setStep] = useState(Math.max(initialStep, firstStep));
  // La cartella consigliata è il default; chi vuole altro scrive il percorso.
  const [location, setLocation] = useState<"suggested" | "custom">("suggested");
  const [folder, setFolder] = useState(defaultFolder);
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [dataDir, setDataDir] = useState("");
  const [recoveryKey, setRecoveryKey] = useState(initialRecoveryKey);
  const [saved, setSaved] = useState(initialStep > 2);
  const [currency, setCurrency] = useState((currencies ?? FALLBACK_CURRENCIES)[0] ?? "EUR");
  const [accountName, setAccountName] = useState("");
  const [accountKind, setAccountKind] = useState("asset");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [copied, setCopied] = useState(false);

  const list = currencies && currencies.length > 0 ? currencies : FALLBACK_CURRENCIES;

  const start = async () => {
    if (!folder.trim()) {
      setError(tr("Scegli la cartella dei dati."));
      return;
    }
    if (password.length < 8) {
      setError(tr("La password deve avere almeno 8 caratteri."));
      return;
    }
    if (password !== confirm) {
      setError(tr("Le due password non coincidono."));
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const result = await onStart({ folder: folder.trim(), password });
      setRecoveryKey(result.recoveryKey);
      setDataDir(result.dataDir);
      setStep(2);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : tr("Creazione non riuscita."));
    } finally {
      setBusy(false);
    }
  };

  const finish = async (withAccount: boolean) => {
    setBusy(true);
    setError(null);
    try {
      await onFinish({
        baseCurrency: currency,
        accountName: withAccount ? accountName.trim() : "",
        accountKind,
      });
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : tr("Chiusura non riuscita."));
      setBusy(false);
    }
  };

  const copy = async () => {
    try {
      await navigator.clipboard?.writeText(recoveryKey);
      setCopied(true);
    } catch {
      setError(tr("Copia non disponibile: seleziona il testo e copialo a mano."));
    }
  };

  const advance = () => {
    if (busy) return;
    setError(null);
    if (step === 0) {
      if (!folder.trim()) {
        setError(tr("Scegli la cartella dei dati."));
        return;
      }
      setStep(1);
      return;
    }
    if (step === 1) {
      void start();
      return;
    }
    if (step === 2) {
      if (!saved) {
        setError(tr("Conferma di aver copiato o stampato la chiave."));
        return;
      }
      setStep(3);
      return;
    }
    if (step === 3) {
      setStep(4);
    }
  };

  return (
    <Procedura
      title={tr("Primo avvio")}
      question={tr("Da dove parto?")}
      steps={steps}
      current={mobile ? step - 1 : step}
      onBack={() => {
        setError(null);
        setStep((value) => Math.max(firstStep, value - 1));
      }}
      onContinue={advance}
    >
      <div data-first-run-ready="1">
        {error && (
          <p className="mb-4 border border-neg/30 bg-neg-soft px-3 py-2 text-[12px] text-neg" role="alert">
            {error}
          </p>
        )}

        {step === 0 && (
          <div className="grid gap-4">
            <p className="text-[13px] leading-relaxed text-ink-2">
              {tr(
                "Qui Cifra crea l'archivio cifrato. Nessun account, nessun cloud: la cartella resta sul tuo computer.",
              )}
            </p>
            <fieldset className="grid gap-2">
              <legend className="label">{tr("Dove salvo l'archivio")}</legend>
              <label className="flex items-center gap-2 text-[13px]">
                <input
                  type="radio"
                  name="first-run-folder"
                  checked={location === "suggested"}
                  disabled={busy}
                  onChange={() => {
                    setLocation("suggested");
                    setFolder(defaultFolder);
                    setError(null);
                  }}
                />
                {tr("Cartella consigliata")}
              </label>
              <label className="flex items-center gap-2 text-[13px]">
                <input
                  type="radio"
                  name="first-run-folder"
                  checked={location === "custom"}
                  disabled={busy}
                  onChange={() => {
                    setLocation("custom");
                    setError(null);
                  }}
                />
                {tr("Scrivi il percorso")}
              </label>
            </fieldset>
            <label className="block">
              <span className="label">{tr("Cartella dei dati")}</span>
              <input
                className="field mt-1 font-mono text-[12px]"
                aria-label={tr("Cartella dei dati")}
                value={folder}
                disabled={busy}
                onChange={(event) => {
                  setLocation("custom");
                  setFolder(event.target.value);
                  setError(null);
                }}
                aria-describedby="first-run-folder-hint"
              />
            </label>
            <p id="first-run-folder-hint" className="text-[12px] text-muted">
              {tr("In una cartella già usata da Cifra l'archivio non viene sovrascritto.")}
            </p>
            <details className="text-[12px] text-muted">
              <summary className="cursor-pointer text-ink-2">
                {tr("Cosa viene scritto nella cartella")}
              </summary>
              <p className="mt-2 leading-relaxed">
                {tr(
                  "Nella cartella finiscono tre file: cifra.vault (l'archivio cifrato), keys.json (le chiavi protette dalla password) e config.json (il puntatore alla cartella).",
                )}
              </p>
            </details>
          </div>
        )}

        {step === 1 && (
          <div className="grid gap-4">
            <p className="text-[13px] leading-relaxed text-ink-2">
              {tr(
                "La password sigilla l'archivio. Con la chiave di recupero potrai riaprirle anche se la dimentichi.",
              )}
            </p>
            <label className="block">
              <span className="label">{tr("Password")}</span>
              <input
                type="password"
                className="field mt-1"
                aria-label={tr("Password")}
                autoComplete="new-password"
                value={password}
                disabled={busy}
                onChange={(event) => {
                  setPassword(event.target.value);
                  setError(null);
                }}
                aria-describedby="first-run-password-hint"
              />
            </label>
            <label className="block">
              <span className="label">{tr("Ripeti la password")}</span>
              <input
                type="password"
                className="field mt-1"
                aria-label={tr("Ripeti la password")}
                autoComplete="new-password"
                value={confirm}
                disabled={busy}
                onChange={(event) => {
                  setConfirm(event.target.value);
                  setError(null);
                }}
              />
            </label>
            <p id="first-run-password-hint" className="text-[12px] text-muted">
              {tr("Almeno 8 caratteri. La password non viene salvata da nessuna parte.")}
            </p>
            {!mobile && (
              <p className="text-[12px] text-muted">
                {tr("Cartella scelta")}: <span className="font-mono">{folder}</span>
              </p>
            )}
          </div>
        )}

        {step === 2 && (
          <div className="grid gap-4">
            <p className="text-[13px] leading-relaxed text-ink-2">
              {tr(
                "Questa chiave apre l'archivio se dimentichi la password. Viene mostrata una sola volta: stampala o custodiscila in un posto sicuro.",
              )}
            </p>
            <label className="block">
              <span className="label">{tr("Chiave di recupero")}</span>
              <textarea
                className="field mt-1 h-24 w-full resize-none font-mono text-[12px]"
                aria-label={tr("Chiave di recupero")}
                readOnly
                value={recoveryKey || tr("La chiave compare qui dopo la creazione.")}
              />
            </label>
            <div className="flex flex-wrap gap-2">
              <button type="button" className="btn h-8 text-[12px]" onClick={() => void copy()}>
                <Icon name="copy" size={14} />
                {copied ? tr("Copiata") : tr("Copia")}
              </button>
              <button type="button" className="btn h-8 text-[12px]" onClick={() => window.print()}>
                <Icon name="print" size={14} />
                {tr("Stampa")}
              </button>
            </div>
            <label className="flex items-start gap-2 text-[13px]">
              <input
                type="checkbox"
                className="mt-0.5"
                checked={saved}
                onChange={(event) => {
                  setSaved(event.target.checked);
                  setError(null);
                }}
              />
              {tr("Ho copiato o stampato la chiave di recupero")}
            </label>
            {dataDir && (
              <p className="text-[12px] text-muted">
                {tr("Archivio creato in")}: <span className="font-mono">{dataDir}</span>
              </p>
            )}
          </div>
        )}

        {step === 3 && (
          <div className="grid gap-4">
            <p className="text-[13px] leading-relaxed text-ink-2">
              {tr(
                "I report e i totali usano questa valuta. I movimenti restano nella valuta del loro conto.",
              )}
            </p>
            <label className="block max-w-[240px]">
              <span className="label">{tr("Valuta di riferimento")}</span>
              <select
                className="field mt-1"
                aria-label={tr("Valuta di riferimento")}
                value={currency}
                disabled={busy}
                onChange={(event) => setCurrency(event.target.value)}
              >
                {list.map((code) => (
                  <option key={code} value={code}>
                    {code}
                  </option>
                ))}
              </select>
            </label>
          </div>
        )}

        {step === 4 && (
          <div className="grid gap-4">
            <p className="text-[13px] leading-relaxed text-ink-2">
              {tr("Puoi registrare il primo conto adesso oppure importare un estratto conto dalla pagina Importazioni.")}
            </p>
            <label className="block">
              <span className="label">{tr("Nome del conto")}</span>
              <input
                className="field mt-1"
                aria-label={tr("Nome del conto")}
                value={accountName}
                disabled={busy}
                placeholder={tr("Conto corrente")}
                onChange={(event) => setAccountName(event.target.value)}
              />
            </label>
            <label className="block max-w-[320px]">
              <span className="label">{tr("Tipo di conto")}</span>
              <select
                className="field mt-1"
                aria-label={tr("Tipo di conto")}
                value={accountKind}
                disabled={busy}
                onChange={(event) => setAccountKind(event.target.value)}
              >
                {ACCOUNT_KINDS.map((entry) => (
                  <option key={entry.value} value={entry.value}>
                    {tr(entry.label)}
                  </option>
                ))}
              </select>
            </label>
            <div className="flex flex-wrap gap-2">
              <button
                type="button"
                className="btn btn-primary h-8 text-[12px]"
                disabled={busy || !accountName.trim()}
                onClick={() => void finish(true)}
              >
                {busy ? tr("Preparazione in corso…") : tr("Crea il conto e apri Cifra")}
                <Icon name="arrowRight" size={14} />
              </button>
              <button
                type="button"
                className="btn h-8 text-[12px]"
                disabled={busy}
                onClick={() => void finish(false)}
              >
                {tr("Apri Cifra senza conti")}
              </button>
            </div>
          </div>
        )}
      </div>
    </Procedura>
  );
}
