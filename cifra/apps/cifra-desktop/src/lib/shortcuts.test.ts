import { beforeEach, describe, expect, test } from "bun:test";

import {
  DEFAULT_SHORTCUTS,
  comboFromEvent,
  isDefaultShortcuts,
  matchesCombo,
  normalizeCombo,
  parseCombo,
  validateShortcuts,
} from "./shortcuts";

const event = (key: string, extra: Partial<KeyboardEvent> = {}) => ({
  key,
  ctrlKey: false,
  metaKey: false,
  shiftKey: false,
  altKey: false,
  ...extra,
});

describe("scorciatoie (IMP-6)", () => {
  test("legge e normalizza i tasti scritti in tavola", () => {
    expect(normalizeCombo("ctrl+shift+p")).toBe("Ctrl+Shift+P");
    expect(normalizeCombo("Ctrl + K")).toBe("Ctrl+K");
    expect(normalizeCombo("cmdorctrl+alt+f4")).toBe("Ctrl+Alt+F4");
    expect(parseCombo("Ctrl+Shift+P")).toEqual({ ctrl: true, shift: true, alt: false, key: "P" });
    expect(normalizeCombo("")).toBeNull();
    expect(normalizeCombo("Ctrl+Shift")).toBeNull();
    expect(normalizeCombo("Ctrl+Shift+PageUpDown")).toBeNull();
  });

  test("riconosce il tasto premuto solo con gli stessi modificatori", () => {
    expect(matchesCombo(event("k", { ctrlKey: true }), "Ctrl+K")).toBe(true);
    expect(matchesCombo(event("K", { metaKey: true }), "Ctrl+K")).toBe(true);
    expect(matchesCombo(event("k", { ctrlKey: true, shiftKey: true }), "Ctrl+K")).toBe(false);
    expect(matchesCombo(event("p", { ctrlKey: true }), "Ctrl+Shift+P")).toBe(false);
  });

  test("la cattura rifiuta i tasti senza modificatori", () => {
    expect(comboFromEvent(event("k"))).toBeNull();
    expect(comboFromEvent(event("Control", { ctrlKey: true }))).toBeNull();
    expect(comboFromEvent(event("j", { ctrlKey: true, shiftKey: true }))).toBe("Ctrl+Shift+J");
    expect(comboFromEvent(event("F2"))).toBe("F2");
  });

  test("i conflitti e i tasti illeggibili si vedono prima di salvare", () => {
    expect(validateShortcuts(DEFAULT_SHORTCUTS)).toEqual([]);
    const duplicate = validateShortcuts({ ...DEFAULT_SHORTCUTS, theme: "Ctrl+K" });
    expect(duplicate).toEqual(["duplicate:palette:theme"]);
    const broken = validateShortcuts({ ...DEFAULT_SHORTCUTS, density: "Shift+Shift" });
    expect(broken).toEqual(["invalid:density"]);
  });

  test("il ripristino riporta i tasti predefiniti", () => {
    expect(isDefaultShortcuts(DEFAULT_SHORTCUTS)).toBe(true);
    expect(isDefaultShortcuts({ ...DEFAULT_SHORTCUTS, theme: "Ctrl+Shift+Y" })).toBe(false);
  });
});

describe("preferenze di lettura (IMP-5)", () => {
  let values: Record<string, string>;

  beforeEach(() => {
    values = {};
    Object.defineProperty(globalThis, "localStorage", {
      configurable: true,
      writable: true,
      value: {
        getItem: (key: string) => values[key] ?? null,
        setItem: (key: string, value: string) => {
          values[key] = value;
        },
      },
    });
  });

  test("le preferenze assenti tornano ai valori di partenza", async () => {
    const preferences = await import("./preferences");
    expect(preferences.readTheme()).toBe("system");
    expect(preferences.readDensity()).toBe("comfortable");
    expect(preferences.readTextSize()).toBe("normal");
    expect(preferences.readDateStyle()).toBe("it");
    expect(preferences.readNumberStyle()).toBe("it");
  });

  test("le preferenze salvate si rileggono", async () => {
    const preferences = await import("./preferences");
    preferences.savePreference("textSize", "large");
    preferences.savePreference("dateStyle", "iso");
    preferences.savePreference("numberStyle", "en");
    expect(preferences.readTextSize()).toBe("large");
    expect(preferences.readDateStyle()).toBe("iso");
    expect(preferences.readNumberStyle()).toBe("en");
  });

  test("un valore ignoto non rompe la lettura", async () => {
    values["cifra.textSize"] = "enorme";
    const preferences = await import("./preferences");
    expect(preferences.readTextSize()).toBe("normal");
  });

  test("il formato dei numeri segue la preferenza, non la lingua", async () => {
    const preferences = await import("./preferences");
    expect(preferences.numberLocale("it")).toBe("it-IT");
    expect(preferences.numberLocale("en")).toBe("en-US");
    expect(preferences.numberLocale("it", "en")).toBe("en-US");
  });
});
