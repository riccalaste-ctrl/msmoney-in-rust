/**
 * Preferenze di lettura (IMP-5): tema, densità, dimensione del testo e formati.
 *
 * Vivono su questo dispositivo (`localStorage`), come lingua e tema già
 * facevano. Nessuna preferenza tocca l'archivio cifrato: sono scelte di
 * lettura, non dati finanziari.
 */

export type Theme = "light" | "dark" | "system";
export type Density = "comfortable" | "compact";
export type TextSize = "normal" | "large" | "xlarge";
export type DateStyle = "it" | "iso" | "long";
export type NumberStyle = "it" | "en";

export const THEME_VALUES: Theme[] = ["light", "dark", "system"];
export const DENSITY_VALUES: Density[] = ["comfortable", "compact"];
export const TEXT_SIZE_VALUES: TextSize[] = ["normal", "large", "xlarge"];
export const DATE_STYLE_VALUES: DateStyle[] = ["it", "iso", "long"];
export const NUMBER_STYLE_VALUES: NumberStyle[] = ["it", "en"];

function read(key: string): string | null {
  try {
    return localStorage.getItem(`cifra.${key}`);
  } catch {
    return null;
  }
}

function write(key: string, value: string): void {
  try {
    localStorage.setItem(`cifra.${key}`, value);
  } catch {
    // Un ambiente senza storage (test SSR) non deve rompere la pagina.
  }
}

export function readTheme(): Theme {
  const stored = read("theme");
  return stored === "light" || stored === "dark" || stored === "system" ? stored : "system";
}

export function readDensity(): Density {
  return read("density") === "compact" ? "compact" : "comfortable";
}

export function readTextSize(): TextSize {
  const stored = read("textSize");
  return stored === "large" || stored === "xlarge" ? stored : "normal";
}

export function readDateStyle(): DateStyle {
  const stored = read("dateStyle");
  return stored === "iso" || stored === "long" ? stored : "it";
}

export function readNumberStyle(): NumberStyle {
  return read("numberStyle") === "en" ? "en" : "it";
}

export function savePreference(
  key: "theme" | "density" | "textSize" | "dateStyle" | "numberStyle",
  value: string,
): void {
  write(key, value);
}

// Stato vivo letto da `format.ts`: tenere la preferenza in un modulo evita di
// passare due parametri a ogni chiamata di formattazione.
let dateStyle: DateStyle = "it";
let numberStyle: NumberStyle = "it";

export function setDateStyle(value: DateStyle): void {
  dateStyle = value;
}

export function getDateStyle(): DateStyle {
  return dateStyle;
}

export function setNumberStyle(value: NumberStyle): void {
  numberStyle = value;
}

export function getNumberStyle(): NumberStyle {
  return numberStyle;
}

/** Tag di lingua per i numeri: la preferenza vince sulla lingua dell'interfaccia. */
export function numberLocale(locale: string, style: NumberStyle = numberStyle): string {
  if (style === "en") return "en-US";
  return locale === "en" ? "en-US" : "it-IT";
}

/** Applica la dimensione del testo alla radice: la scala sta in `main.css`. */
export function applyTextSize(size: TextSize): void {
  if (typeof document === "undefined") return;
  if (size === "normal") {
    delete document.documentElement.dataset.textSize;
  } else {
    document.documentElement.dataset.textSize = size;
  }
}

/** Etichette per la pagina, tradotte con `tr()` dal chiamante. */
export const DATE_STYLE_SAMPLE = "2026-11-30";
export const NUMBER_SAMPLE = 1234567.891;
export const MONEY_SAMPLE = 123456789;

/** Testi di esempio della preferenza, senza Intl: servono alla descrizione. */
export function dateStylePattern(style: DateStyle): string {
  if (style === "iso") return "2026-11-30";
  if (style === "long") return "30 novembre 2026";
  return "30/11/2026";
}

export function numberStylePattern(style: NumberStyle): string {
  return style === "en" ? "1,234,567.89" : "1.234.567,89";
}
