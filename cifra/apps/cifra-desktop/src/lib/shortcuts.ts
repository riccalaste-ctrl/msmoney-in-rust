/**
 * Scorciatoie da tastiera (IMP-6): elenco, tasti predefiniti, lettura e
 * salvataggio su questo dispositivo, validazione dei conflitti.
 *
 * Solo le azioni che esistono davvero nell'app stanno in questo elenco: la
 * tabella della pagina non promette tasti che non fanno niente.
 */

export type ShortcutId = "palette" | "privacy" | "theme" | "density";

export const SHORTCUT_IDS: ShortcutId[] = ["palette", "privacy", "theme", "density"];

export const DEFAULT_SHORTCUTS: Record<ShortcutId, string> = {
  palette: "Ctrl+K",
  privacy: "Ctrl+Shift+P",
  theme: "Ctrl+Shift+T",
  density: "Ctrl+Shift+D",
};

export type ShortcutMap = Record<ShortcutId, string>;

export interface Combo {
  ctrl: boolean;
  shift: boolean;
  alt: boolean;
  key: string;
}

const NAMED_KEYS = new Set([
  "enter",
  "escape",
  "space",
  "tab",
  "backspace",
  "delete",
  "home",
  "end",
  "pageup",
  "pagedown",
  "arrowup",
  "arrowdown",
  "arrowleft",
  "arrowright",
  "insert",
  ...Array.from({ length: 12 }, (_, index) => `f${index + 1}`),
]);

function normalizeKey(key: string): string {
  if (key === " ") return "Space";
  if (key.length === 1) return key.toUpperCase();
  return key.charAt(0).toUpperCase() + key.slice(1);
}

/** «ctrl+shift+p» → `{ ctrl, shift, alt, key }`; `null` se non è un tasto valido. */
export function parseCombo(text: string): Combo | null {
  const parts = text
    .split("+")
    .map((part) => part.trim())
    .filter(Boolean);
  if (parts.length === 0) return null;
  const combo: Combo = { ctrl: false, shift: false, alt: false, key: "" };
  for (const part of parts) {
    const lower = part.toLowerCase();
    if (lower === "ctrl" || lower === "control" || lower === "cmdorctrl") combo.ctrl = true;
    else if (lower === "shift") combo.shift = true;
    else if (lower === "alt" || lower === "option") combo.alt = true;
    else if (lower === "meta" || lower === "cmd" || lower === "super") combo.ctrl = true;
    else if (!combo.key) combo.key = normalizeKey(part);
    else return null;
  }
  if (!combo.key) return null;
  const usable = combo.key.length === 1 || NAMED_KEYS.has(combo.key.toLowerCase());
  if (!usable) return null;
  return combo;
}

/** Il tasto così com'è scritto in tavola: «Ctrl+Shift+P». */
export function normalizeCombo(text: string): string | null {
  const combo = parseCombo(text);
  if (!combo) return null;
  const parts: string[] = [];
  if (combo.ctrl) parts.push("Ctrl");
  if (combo.shift) parts.push("Shift");
  if (combo.alt) parts.push("Alt");
  parts.push(combo.key);
  return parts.join("+");
}

/** Combo dal tasto premuto, con Ctrl e Alt obbligatori o un tasto funzione. */
export function comboFromEvent(event: {
  key: string;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
}): string | null {
  const key = normalizeKey(event.key);
  if (key === "Control" || key === "Shift" || key === "Alt" || key === "Meta") return null;
  const isFunction = /^F\d{1,2}$/.test(key);
  const hasModifier = event.ctrlKey || event.metaKey || event.altKey;
  if (!hasModifier && !isFunction) return null;
  const parts: string[] = [];
  if (event.ctrlKey || event.metaKey) parts.push("Ctrl");
  if (event.shiftKey) parts.push("Shift");
  if (event.altKey) parts.push("Alt");
  parts.push(key);
  return parts.join("+");
}

export function matchesCombo(
  event: { key: string; ctrlKey: boolean; metaKey: boolean; shiftKey: boolean; altKey: boolean },
  combo: string,
): boolean {
  const parsed = parseCombo(combo);
  if (!parsed) return false;
  const key = normalizeKey(event.key);
  return (
    key.toLowerCase() === parsed.key.toLowerCase() &&
    (event.ctrlKey || event.metaKey) === parsed.ctrl &&
    event.shiftKey === parsed.shift &&
    event.altKey === parsed.alt
  );
}

/** Errori da mostrare in pagina: tasto illeggibile o doppione. */
export function validateShortcuts(map: ShortcutMap): string[] {
  const errors: string[] = [];
  const seen = new Map<string, ShortcutId>();
  for (const id of SHORTCUT_IDS) {
    const value = map[id] ?? "";
    const normalized = normalizeCombo(value);
    if (!normalized) {
      // Il chiamante traduce il testo con i placeholder.
      errors.push(`invalid:${id}`);
      continue;
    }
    const previous = seen.get(normalized);
    if (previous) {
      errors.push(`duplicate:${previous}:${id}`);
    } else {
      seen.set(normalized, id);
    }
  }
  return errors;
}

export function readShortcuts(): ShortcutMap {
  let stored: string | null = null;
  try {
    stored = localStorage.getItem("cifra.shortcuts");
  } catch {
    stored = null;
  }
  const map: ShortcutMap = { ...DEFAULT_SHORTCUTS };
  if (!stored) return map;
  try {
    const parsed = JSON.parse(stored) as Partial<ShortcutMap>;
    for (const id of SHORTCUT_IDS) {
      const value = parsed[id];
      if (typeof value === "string" && normalizeCombo(value)) {
        map[id] = normalizeCombo(value) as string;
      }
    }
  } catch {
    return { ...DEFAULT_SHORTCUTS };
  }
  return map;
}

export function saveShortcuts(map: ShortcutMap): void {
  try {
    localStorage.setItem("cifra.shortcuts", JSON.stringify(map));
  } catch {
    // Senza storage la preferenza vale per la sessione.
  }
}

export function isDefaultShortcuts(map: ShortcutMap): boolean {
  return SHORTCUT_IDS.every((id) => normalizeCombo(map[id] ?? "") === DEFAULT_SHORTCUTS[id]);
}
