import { useState } from "react";
import { it, tr } from "../lib/i18n";
import { Icon } from "./Icons";

interface UnlockProps {
  onUnlock: (password: string) => Promise<void>;
  onRecover: (recoveryKey: string, newPassword: string) => Promise<void>;
  onDemo: () => void;
  vaultState: { exists: boolean; encrypted: boolean } | null;
}

export function Unlock({ onUnlock, onRecover, onDemo, vaultState }: UnlockProps) {
  const [mode, setMode] = useState<"password" | "recovery">("password");
  const [password, setPassword] = useState("");
  const [recoveryKey, setRecoveryKey] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const plaintext = vaultState?.exists === true && vaultState.encrypted === false;

  const submit = async () => {
    if (!plaintext && password.length < 8) {
      setError(tr("La password deve avere almeno 8 caratteri."));
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await onUnlock(plaintext ? "" : password);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : tr("Sblocco non riuscito"));
    } finally {
      setBusy(false);
    }
  };

  const submitRecovery = async () => {
    if (!recoveryKey.trim()) {
      setError(tr("Inserisci la chiave di recupero."));
      return;
    }
    if (newPassword.length < 8) {
      setError(tr("La nuova password deve avere almeno 8 caratteri."));
      return;
    }
    if (newPassword !== confirm) {
      setError(tr("Le due nuove password non coincidono."));
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await onRecover(recoveryKey.trim(), newPassword);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : tr("Recupero non riuscito"));
    } finally {
      setBusy(false);
    }
  };

  return (
    <main className="grid min-h-screen grid-cols-1 lg:grid-cols-[1.15fr_1fr]">
      <section className="flex flex-col justify-between bg-base px-8 py-10 lg:px-16 lg:py-14">
        <div>
          <div className="flex items-center gap-3">
            <span
              className="grid h-9 w-9 place-items-center rounded-[10px] bg-brand text-on-brand"
              aria-hidden="true"
            >
              <span className="hero-figure text-[20px] leading-none">C</span>
            </span>
            <div>
              <div className="text-[17px] font-semibold tracking-tight">Cifra</div>
              <div className="text-[12px] text-muted">{it.app.tagline}</div>
            </div>
          </div>

          <h1 className="hero-figure mt-14 max-w-[13ch] text-[56px] leading-[1.02] lg:text-[68px]">
            {it.unlock.title}
          </h1>
          <p className="mt-6 max-w-[46ch] text-[15px] leading-relaxed text-ink-2">
            {plaintext
              ? tr("Cifra apre un archivio locale in chiaro sul tuo computer. Nessun account, nessun cloud, nessuna telemetria: i dati restano sul dispositivo.")
              : it.unlock.lead}
          </p>

          <ul className="mt-12 max-w-[52ch] space-y-3">
            {(plaintext
              ? [
                  tr("L'archivio non è cifrato: non serve una password per aprirlo."),
                  tr("Ogni calcolo finanziario avviene in Rust; l'interfaccia mostra solo risultati."),
                  tr("Rete spenta per default. Nessun servizio esterno, nessun tracciamento."),
                ]
              : [it.unlock.fact1, it.unlock.fact2, it.unlock.fact3]
            ).map((fact) => (
              <li key={fact} className="flex items-start gap-3 text-[13px] text-ink-2">
                <span className="mt-0.5 text-brand">
                  <Icon name="check" size={15} />
                </span>
                {fact}
              </li>
            ))}
          </ul>
        </div>
        <p className="mt-12 text-[11px] text-muted">{it.unlock.footer}</p>
      </section>

      <section className="flex items-center justify-center border-t border-line bg-panel px-6 py-10 lg:border-l lg:border-t-0">
        <div className="w-full max-w-[380px]">
          <div className="panel bg-raised p-6">
            <div className="mb-5 flex items-center gap-2 text-brand">
              <Icon name={mode === "password" && !plaintext ? "lock" : plaintext ? "check" : "key"} size={18} />
              <span className="text-[13px] font-semibold text-ink">
                {mode === "password" ? it.app.local : tr("Recupero archivio")}
              </span>
            </div>

            {mode === "password" ? (
              <>
                {plaintext ? (
                  <>
                    <p className="mb-3 text-[12px] leading-relaxed text-muted">
                      {tr("Questo archivio non è cifrato: si apre senza password.")}
                    </p>
                    {error && <p className="mb-2 text-[12px] text-neg">{error}</p>}
                    <button
                      type="button"
                      className="btn btn-primary w-full justify-center"
                      onClick={() => void submit()}
                      disabled={busy}
                    >
                      {busy ? tr("Apertura in corso…") : tr("Apri senza password")}
                      <Icon name="arrowRight" size={15} />
                    </button>
                  </>
                ) : (
                  <>
                    <label className="label" htmlFor="password">
                      {it.unlock.password}
                    </label>
                    <input
                      id="password"
                      type="password"
                      className="field mt-2"
                      value={password}
                      autoComplete="current-password"
                      onChange={(event) => {
                        setPassword(event.target.value);
                        setError(null);
                      }}
                      onKeyDown={(event) => {
                        if (event.key === "Enter") void submit();
                      }}
                    />
                    {error && <p className="mt-2 text-[12px] text-neg">{error}</p>}
                    <button
                      type="button"
                      className="btn btn-primary mt-3 w-full justify-center"
                      onClick={() => void submit()}
                      disabled={busy}
                    >
                      {busy ? tr("Sblocco in corso…") : it.unlock.open}
                      <Icon name="arrowRight" size={15} />
                    </button>
                    <button
                      type="button"
                      className="btn btn-ghost mt-2 w-full justify-center text-[12px]"
                      onClick={() => {
                        setMode("recovery");
                        setError(null);
                      }}
                    >
                      <Icon name="key" size={14} />
                      {it.unlock.recovery}
                    </button>
                  </>
                )}
              </>
            ) : (
              <>
                <p className="mb-3 text-[12px] leading-relaxed text-muted">
                  {tr("La chiave di recupero vale una sola volta: dopo il recupero ne viene generata una nuova.")}
                </p>
                <label className="label" htmlFor="recovery-key">
                  {tr("Chiave di recupero")}
                </label>
                <textarea
                  id="recovery-key"
                  className="field mt-2 h-20 w-full resize-none font-mono text-[12px]"
                  value={recoveryKey}
                  onChange={(event) => {
                    setRecoveryKey(event.target.value);
                    setError(null);
                  }}
                />
                <label className="label mt-3 block" htmlFor="recovery-password">
                  {tr("Nuova password")}
                </label>
                <input
                  id="recovery-password"
                  type="password"
                  className="field mt-2"
                  value={newPassword}
                  autoComplete="new-password"
                  onChange={(event) => {
                    setNewPassword(event.target.value);
                    setError(null);
                  }}
                />
                <label className="label mt-3 block" htmlFor="recovery-confirm">
                  {tr("Conferma nuova password")}
                </label>
                <input
                  id="recovery-confirm"
                  type="password"
                  className="field mt-2"
                  value={confirm}
                  autoComplete="new-password"
                  onChange={(event) => {
                    setConfirm(event.target.value);
                    setError(null);
                  }}
                  onKeyDown={(event) => {
                    if (event.key === "Enter") void submitRecovery();
                  }}
                />
                {error && <p className="mt-2 text-[12px] text-neg">{error}</p>}
                <button
                  type="button"
                  className="btn btn-primary mt-3 w-full justify-center"
                  onClick={() => void submitRecovery()}
                  disabled={busy}
                >
                  {busy ? tr("Recupero in corso…") : tr("Recupera archivio")}
                  <Icon name="arrowRight" size={15} />
                </button>
                <button
                  type="button"
                  className="btn btn-ghost mt-2 w-full justify-center text-[12px]"
                  onClick={() => {
                    setMode("password");
                    setError(null);
                  }}
                >
                  {tr("Torna alla password")}
                </button>
              </>
            )}
          </div>

          <div className="mt-5 panel p-6">
            <div className="label text-brand">{it.app.demo}</div>
            <h2 className="mt-1 text-[16px] font-semibold">{it.unlock.demoTitle}</h2>
            <p className="mt-2 text-[12px] leading-relaxed text-ink-2">{it.unlock.demoText}</p>
            <button type="button" className="btn mt-4 w-full justify-center" onClick={onDemo}>
              {it.actions.demoEnter}
              <Icon name="arrowRight" size={15} />
            </button>
          </div>
          <p className="mt-4 text-center text-[11px] text-muted">{it.unlock.demoNote}</p>
        </div>
      </section>
    </main>
  );
}
