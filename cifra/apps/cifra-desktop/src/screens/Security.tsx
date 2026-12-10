import { useState } from "react";
import type { ScreenProps } from "../App";
import { Tavola } from "../components/EditorialTemplates";
import { Icon } from "../components/Icons";
import { changePassword, rotateRecovery, setAutoLock } from "../lib/backend";
import { formatDateTime } from "../lib/format";
import { tr } from "../lib/i18n";

/** Le scelte del blocco automatico, in minuti: le stesse che accetta il motore (1–120). */
const AUTO_LOCK_CHOICES = [1, 5, 15, 30, 60];

export interface SecurityProps {
  security: ScreenProps["security"];
  onSecurity: ScreenProps["onSecurity"];
  privacy: boolean;
  onPrivacy: ScreenProps["onPrivacy"];
  onLock: ScreenProps["onLock"];
}

function minutesLabel(minutes: number): string {
  return minutes === 1 ? tr("1 minuto") : tr("{n} minuti", { n: minutes });
}

/**
 * IMP-1 — «Sicurezza». Modello T1 `Tavola`: lo stato dell'archivio in evidenza,
 * poi le tre sezioni che agiscono (blocco e privacy, password, chiave di
 * recupero) e le regole a margine.
 *
 * Password, chiave e cifratura stanno nel portachiavi; blocco automatico e
 * Privacy Mode sono impostazioni dell'archivio e le legge il motore. La pagina
 * non calcola nulla: mostra e inoltra quello che risponde il motore.
 */
export function Security({ security, onSecurity, privacy, onPrivacy, onLock }: SecurityProps) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [current, setCurrent] = useState("");
  const [next, setNext] = useState("");
  const [confirm, setConfirm] = useState("");
  const [recoveryPassword, setRecoveryPassword] = useState("");
  const [recoveryKey, setRecoveryKey] = useState<string | null>(null);

  const reset = () => {
    setError(null);
    setNotice(null);
  };

  const submitPassword = async () => {
    reset();
    if (next.length < security.password_min_length) {
      setError(
        tr("La nuova password deve avere almeno {n} caratteri.", {
          n: security.password_min_length,
        }),
      );
      return;
    }
    if (next !== confirm) {
      setError(tr("Le due nuove password non coincidono."));
      return;
    }
    setBusy(true);
    try {
      onSecurity(await changePassword({ current_password: current, new_password: next }));
      setCurrent("");
      setNext("");
      setConfirm("");
      setNotice(tr("Password aggiornata. Al prossimo avvio usa quella nuova."));
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : tr("Cambio password non riuscito"));
    } finally {
      setBusy(false);
    }
  };

  const generateRecovery = async () => {
    reset();
    setBusy(true);
    try {
      const result = await rotateRecovery(recoveryPassword);
      setRecoveryKey(result.recovery_key);
      setRecoveryPassword("");
      setNotice(tr("Nuova chiave di recupero generata: mostrala una sola volta."));
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : tr("Generazione chiave non riuscita"));
    } finally {
      setBusy(false);
    }
  };

  const updateAutoLock = async (minutes: number) => {
    reset();
    setBusy(true);
    try {
      onSecurity(await setAutoLock(minutes));
      setNotice(tr("Blocco automatico impostato a {duration}.", { duration: minutesLabel(minutes) }));
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : tr("Impostazione non salvata"));
    } finally {
      setBusy(false);
    }
  };

  const lastUnlock = security.last_unlock_at
    ? formatDateTime(security.last_unlock_at)
    : tr("Nessuno sblocco registrato");

  return (
    <Tavola
      embedded
      title={tr("Sicurezza")}
      question={tr("Chi può aprire questo archivio, e cosa resta aperto quando mi allontano?")}
      period={tr("Impostazioni dell'archivio")}
      margin={
        <>
          <p data-security-last-unlock={security.last_unlock_at ?? ""}>
            {tr("Ultimo sblocco: {when}.", { when: lastUnlock })}
          </p>
          <p>
            {tr(
              "La chiave di recupero non si può rigenerare senza la password: se la perdi entrambe, l'archivio non si apre più.",
            )}
          </p>
          <p>
            {tr(
              "Password e chiave stanno nel portachiavi accanto all'archivio; blocco automatico e Privacy Mode sono impostazioni dell'archivio.",
            )}
          </p>
        </>
      }
    >
      <div data-security-ready="1">
        <section className="mb-6" aria-label={tr("Stato dell'archivio")}>
          <h2 className="mb-2">{tr("Stato dell'archivio")}</h2>
          <table className="ed-lines">
            <caption className="text-[11px] text-muted">
              {tr("Quello che il motore riporta adesso, non una copia in pagina.")}
            </caption>
            <tbody>
              <tr>
                <th scope="row">{tr("Cifratura")}</th>
                <td data-security-encrypted={security.encrypted ? "1" : "0"}>
                  {security.encrypted
                    ? tr("Sigillato con XChaCha20-Poly1305")
                    : tr("Archivio in chiaro, senza password")}
                </td>
              </tr>
              <tr>
                <th scope="row">{tr("Password minima")}</th>
                <td className="tnum" data-security-min-length={security.password_min_length}>
                  {tr("{n} caratteri", { n: security.password_min_length })}
                </td>
              </tr>
              <tr>
                <th scope="row">{tr("Blocco automatico")}</th>
                <td data-security-autolock={security.auto_lock_minutes}>
                  {minutesLabel(security.auto_lock_minutes)}
                </td>
              </tr>
              <tr>
                <th scope="row">{tr("Privacy Mode")}</th>
                <td data-security-privacy={privacy ? "1" : "0"}>
                  {privacy ? tr("Attiva: gli importi sono offuscati") : tr("Spenta")}
                </td>
              </tr>
              <tr>
                <th scope="row">{tr("Ultimo sblocco")}</th>
                <td className="tnum">{lastUnlock}</td>
              </tr>
            </tbody>
          </table>
        </section>

        {notice && (
          <p
            role="status"
            className="mb-4 rounded-[6px] border border-pos/30 bg-pos-soft px-3 py-2 text-[12px] text-pos"
            data-security-notice="1"
          >
            {notice}
          </p>
        )}
        {error && (
          <p
            role="alert"
            className="mb-4 rounded-[6px] border border-neg/30 bg-neg-soft px-3 py-2 text-[12px] text-neg"
            data-security-error="1"
          >
            {error}
          </p>
        )}

        <section className="mb-6" aria-label={tr("Blocco e privacy")}>
          <h2 className="mb-1">{tr("Blocco e privacy")}</h2>
          <p className="mb-2 text-[12px] leading-relaxed text-muted">
            {tr("Dopo quanto tempo di inattività la sessione si chiude, e se le cifre restano nascoste.")}
          </p>
          <div className="flex flex-wrap items-end gap-4">
            <label className="grid gap-1">
              <span className="label">{tr("Blocco dopo inattività")}</span>
              <select
                className="field h-8"
                aria-label={tr("Blocco dopo inattività")}
                value={security.auto_lock_minutes}
                disabled={busy}
                data-security-autolock-select="1"
                onChange={(event) => void updateAutoLock(Number(event.target.value))}
              >
                {AUTO_LOCK_CHOICES.map((minutes) => (
                  <option key={minutes} value={minutes}>
                    {minutesLabel(minutes)}
                  </option>
                ))}
              </select>
            </label>
            <button
              type="button"
              className="ed-button"
              aria-pressed={privacy}
              data-security-privacy-toggle="1"
              disabled={busy}
              onClick={() => {
                reset();
                onPrivacy(!privacy);
              }}
            >
              {privacy ? tr("Mostra gli importi") : tr("Nascondi gli importi")}
            </button>
            <button type="button" className="ed-button" data-security-lock="1" onClick={onLock}>
              <Icon name="lock" size={14} /> {tr("Blocca ora")}
            </button>
          </div>
          <p className="mt-2 text-[11px] leading-relaxed text-muted">
            {security.encrypted
              ? tr("Al raggiungimento del tempo la sessione viene chiusa e serve la password.")
              : tr("Al raggiungimento del tempo la sessione viene chiusa; l'archivio in chiaro si riapre senza password.")}
          </p>
        </section>

        <section
          className="mb-6"
          aria-label={tr("Cambia password")}
          aria-disabled={!security.encrypted}
        >
          <h2 className="mb-1">{tr("Cambia password")}</h2>
          <p className="mb-2 text-[12px] leading-relaxed text-muted">
            {security.encrypted
              ? tr("La password attuale viene verificata dal motore; la nuova vale dal prossimo sblocco.")
              : tr("Non disponibile con archivio in chiaro.")}
          </p>
          <div className="flex flex-wrap items-end gap-3">
            <label className="grid gap-1">
              <span className="label">{tr("Password attuale")}</span>
              <input
                className="field h-8"
                type="password"
                autoComplete="current-password"
                disabled={!security.encrypted || busy}
                data-security-password-current="1"
                value={current}
                onChange={(event) => setCurrent(event.target.value)}
              />
            </label>
            <label className="grid gap-1">
              <span className="label">{tr("Nuova password")}</span>
              <input
                className="field h-8"
                type="password"
                autoComplete="new-password"
                disabled={!security.encrypted || busy}
                data-security-password-new="1"
                value={next}
                onChange={(event) => setNext(event.target.value)}
              />
            </label>
            <label className="grid gap-1">
              <span className="label">{tr("Conferma nuova password")}</span>
              <input
                className="field h-8"
                type="password"
                autoComplete="new-password"
                disabled={!security.encrypted || busy}
                data-security-password-confirm="1"
                value={confirm}
                onChange={(event) => setConfirm(event.target.value)}
              />
            </label>
            <button
              type="button"
              className="ed-button ed-primary"
              data-security-password-submit="1"
              disabled={!security.encrypted || busy || !current || !next || !confirm}
              onClick={() => void submitPassword()}
            >
              {tr("Aggiorna password")}
            </button>
          </div>
        </section>

        <section
          aria-label={tr("Chiave di recupero")}
          aria-disabled={!security.encrypted}
        >
          <h2 className="mb-1">{tr("Chiave di recupero")}</h2>
          <p className="mb-2 text-[12px] leading-relaxed text-muted">
            {security.encrypted
              ? tr("Una nuova chiave sostituisce quella precedente, che smette subito di funzionare. Viene mostrata una sola volta.")
              : tr("Non disponibile con archivio in chiaro.")}
          </p>
          <div className="flex flex-wrap items-end gap-3">
            <label className="grid gap-1">
              <span className="label">{tr("Password attuale")}</span>
              <input
                className="field h-8"
                type="password"
                autoComplete="current-password"
                disabled={!security.encrypted || busy}
                data-security-recovery-password="1"
                value={recoveryPassword}
                onChange={(event) => setRecoveryPassword(event.target.value)}
              />
            </label>
            <button
              type="button"
              className="ed-button"
              data-security-recovery-submit="1"
              disabled={!security.encrypted || busy || !recoveryPassword}
              onClick={() => void generateRecovery()}
            >
              <Icon name="key" size={14} /> {tr("Genera nuova chiave")}
            </button>
          </div>
          {recoveryKey && (
            <div className="mt-3 rounded-[8px] border border-brand/30 bg-brand-soft/40 p-3">
              <p className="text-[11px] font-560 text-brand-strong">{tr("Salva ora questa chiave")}</p>
              <textarea
                className="field mt-2 h-20 w-full resize-none font-mono text-[11px]"
                readOnly
                aria-label={tr("Nuova chiave di recupero")}
                data-security-recovery-key="1"
                value={recoveryKey}
              />
            </div>
          )}
        </section>
      </div>
    </Tavola>
  );
}
