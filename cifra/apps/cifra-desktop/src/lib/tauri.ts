/**
 * Ponte verso l'app desktop. In anteprima web le funzioni che richiedono
 * l'archivio reale sono disattivate: nessun calcolo viene simulato in TS.
 *
 * I tipi e i nomi dei comandi arrivano da `bindings.specta.ts`, generato da
 * `cargo xtask bindings`: qui resta solo il comportamento del bridge.
 */
import { commands } from "../bindings.specta";

import { messageForPayload } from "./errors";
import { tr } from "./i18n";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function isDesktop(): boolean {
  return typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);
}

export const desktop: typeof commands = new Proxy(commands, {
  get(target, property, receiver) {
    const value = Reflect.get(target, property, receiver);
    if (typeof value !== "function") return value;
    return (...args: unknown[]) => {
      if (!isDesktop()) {
        return Promise.reject(new Error(tr("Comando disponibile solo nell'app desktop")));
      }
      return Promise.resolve(value(...args)).catch((cause: unknown) => {
        // Il ponte desktop restituisce testo, non un payload: solo le frasi note
        // passano dal catalogo, il resto usa il fallback localizzato.
        throw new Error(messageForPayload(cause));
      });
    };
  },
});
