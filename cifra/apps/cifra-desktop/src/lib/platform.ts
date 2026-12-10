/**
 * Piattaforma del guscio: desktop o telefono.
 *
 * L'interfaccia è una sola (cifra-desktop/src). Dentro il guscio Tauri per
 * iOS/Android la stessa build gira in una WebView di sistema: qui si decide
 * solo l'impaginazione, mai un calcolo. `?shell=mobile` permette di provare
 * il guscio del telefono in un browser normale.
 */

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

const MOBILE_USER_AGENT = /Android|iPhone|iPad|iPod/i;

export function isMobileApp(): boolean {
  if (typeof window === "undefined") return false;
  const forced = new URLSearchParams(window.location.search).get("shell");
  if (forced === "mobile") return true;
  if (forced === "desktop") return false;
  const tauri = Boolean(window.__TAURI_INTERNALS__);
  return tauri && MOBILE_USER_AGENT.test(navigator.userAgent);
}
