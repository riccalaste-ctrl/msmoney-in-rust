/**
 * Errori del motore Rust. Il backend invia un codice stabile e un messaggio
 * tecnico: l'interfaccia mostra sempre una frase del catalogo, mai il testo del
 * server, che in inglese resterebbe italiano.
 */
import { hasPhrase, tr } from "./i18n";

/**
 * Codice stabile → frase italiana del catalogo (`phrasesEn`).
 * Deve restare allineato a `ApiError::code()` in `crates/cifra-api/src/lib.rs`
 * e ai codici del server di anteprima.
 */
export const ERROR_CODE_PHRASES: Record<string, string> = {
  invalid: "Controlla i dati inseriti.",
  not_found: "Elemento non trovato.",
  conflict: "Operazione non consentita.",
  network: "Rete non disponibile.",
  crypto: "Errore di crittografia dell'archivio.",
  store: "Errore di lettura o scrittura dell'archivio.",
  engine: "Errore nel motore di calcolo.",
  domain: "Dati rifiutati dalle regole del dominio.",
  money: "Importo non valido.",
  invest: "Errore nel calcolo del portafoglio.",
  plan: "Errore nel calcolo della pianificazione.",
  report: "Errore nella generazione del rendiconto.",
  import: "Import non riuscito.",
  nothing_to_undo: "Nessuna operazione da annullare.",
  malformed_request: "Richiesta non valida.",
  state_corrupt: "Stato dell'archivio non disponibile.",
  server_error: "Il server ha rifiutato la richiesta.",
};

/** Fallback localizzato per codici sconosciuti o assenti. */
const FALLBACK = "Operazione non riuscita.";

/** Payload d'errore: codice stabile più messaggio tecnico del server. */
export interface ErrorPayload {
  code?: unknown;
  error?: unknown;
  message?: unknown;
}

/** Frase localizzata per un codice; fallback generico se manca o è ignoto. */
export function messageForCode(code: unknown): string {
  const phrase =
    typeof code === "string" && Object.hasOwn(ERROR_CODE_PHRASES, code)
      ? (ERROR_CODE_PHRASES[code] ?? FALLBACK)
      : FALLBACK;
  return tr(phrase);
}

/**
 * Traduce un payload d'errore. Il testo del server passa solo se è già una frase
 * del catalogo (es. gli errori statici del ponte desktop); altrimenti resta il
 * fallback localizzato, così il testo grezzo non arriva mai al DOM.
 */
export function messageForPayload(payload: unknown): string {
  if (typeof payload === "string") {
    // `MarketError::Network` antepone un prefisso tecnico stabile. Se il
    // dettaglio è una frase del catalogo, mostriamo quella (con la causa:
    // MEF irraggiungibile) invece di scartare tutto come testo grezzo.
    const networkPrefix = "rete non disponibile: ";
    if (payload.toLowerCase().startsWith(networkPrefix)) {
      const detail = payload.slice(networkPrefix.length);
      return hasPhrase(detail) ? tr(detail) : tr("Rete non disponibile.");
    }
    return hasPhrase(payload) ? tr(payload) : tr(FALLBACK);
  }
  if (payload && typeof payload === "object") {
    const body = payload as ErrorPayload;
    if (typeof body.code === "string" && body.code) return messageForCode(body.code);
    const text =
      typeof body.error === "string"
        ? body.error
        : typeof body.message === "string"
          ? body.message
          : "";
    if (text && hasPhrase(text)) return tr(text);
  }
  return tr(FALLBACK);
}
