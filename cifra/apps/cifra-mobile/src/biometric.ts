// Sblocco rapido con Face ID, Touch ID o impronta. La password dell'archivio
// resta il modo principale: qui viene conservata solo nel portachiavi (iOS) o
// nel Keystore (Android) dietro il controllo biometrico del sistema, e si
// legge solo dopo un controllo riuscito.
import {
  authenticate,
  checkStatus,
  getData,
  hasData,
  removeData,
  setData,
} from "@choochmeque/tauri-plugin-biometry-api";
import { demoMode } from "./api";

const DOMAIN = "it.cifra.mobile";
const NAME = "vault-password";

export interface BiometricState {
  available: boolean;
  enabled: boolean;
}

function supported(): boolean {
  return !demoMode && "__TAURI_INTERNALS__" in window;
}

function rawText(cause: unknown): string {
  if (typeof cause === "string") return cause;
  if (cause && typeof cause === "object") {
    const record = cause as Record<string, unknown>;
    return [record.code, record.message, record.error, record.cause]
      .filter((value): value is string => typeof value === "string")
      .join(" ");
  }
  return String(cause ?? "");
}

export function errorText(cause: unknown): string {
  const text = rawText(cause).toLowerCase();
  if (text.includes("usercancel") || text.includes("cancel")) {
    return "Operazione biometrica annullata. Puoi usare la password.";
  }
  if (text.includes("lockout")) {
    return "Troppi tentativi: il controllo biometrico è bloccato. Usa la password.";
  }
  if (text.includes("notenrolled")) {
    return "Configura Face ID, Touch ID o l'impronta nelle impostazioni del telefono.";
  }
  if (text.includes("notavailable") || text.includes("passcodenotset")) {
    return "Controllo biometrico non disponibile su questo dispositivo.";
  }
  return "Controllo biometrico non riuscito. Puoi usare la password.";
}

export async function status(): Promise<BiometricState> {
  if (!supported()) return { available: false, enabled: false };
  try {
    const current = await checkStatus();
    if (!current.isAvailable) return { available: false, enabled: false };
    const stored = await hasData({ domain: DOMAIN, name: NAME });
    return { available: true, enabled: stored };
  } catch {
    return { available: false, enabled: false };
  }
}

/// Chiede il controllo biometrico al sistema e restituisce la password salvata.
export async function retrievePassword(): Promise<string> {
  try {
    const response = await getData({
      domain: DOMAIN,
      name: NAME,
      reason: "Sblocca l'archivio Cifra",
      cancelTitle: "Usa la password",
    });
    return response.data;
  } catch (cause) {
    throw new Error(errorText(cause));
  }
}

/// Verifica l'identità e salva la password protetta dal sistema.
export async function enable(password: string): Promise<void> {
  try {
    await authenticate("Attiva lo sblocco rapido di Cifra", {
      allowDeviceCredential: false,
      cancelTitle: "Annulla",
      title: "Attiva lo sblocco rapido",
      subtitle: "Conferma la tua identità",
    });
    await setData({ domain: DOMAIN, name: NAME, data: password });
  } catch (cause) {
    throw new Error(errorText(cause));
  }
}

export async function disable(): Promise<void> {
  if (!supported()) return;
  try {
    await removeData({ domain: DOMAIN, name: NAME });
  } catch {
    // Se non c'era nulla da rimuovere, lo sblocco rapido resta spento.
  }
}
