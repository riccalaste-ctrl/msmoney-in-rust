import { getLocale, localeTag, type Locale } from "./i18n";
import { getDateStyle, getNumberStyle, numberLocale, type DateStyle, type NumberStyle } from "./preferences";

const NBSP = /\u00a0/g;

// I formatter Intl sono costosi da costruire. La griglia virtualizzata li usa
// per ogni cella visibile a ogni frame: senza cache lo scroll scende sotto i
// 60 fps. Le chiavi includono lingua e valuta, quindi il cambio lingua resta
// corretto.
const currencyDigitsCache = new Map<string, number>();
const moneyFormatCache = new Map<string, Intl.NumberFormat>();
const numberFormatCache = new Map<string, Intl.NumberFormat>();
const dateTimeCache = new Map<string, Intl.DateTimeFormat>();
const dateFormatCache = new Map<string, Intl.DateTimeFormat>();

function normalized(text: string): string {
  return text.replace(NBSP, " ");
}

function currencyDigits(currency: string, locale: Locale): number {
  const key = `${locale}:${currency}`;
  const cached = currencyDigitsCache.get(key);
  if (cached !== undefined) return cached;
  try {
    const digits = new Intl.NumberFormat(localeTag(locale), {
      style: "currency",
      currency,
    }).resolvedOptions().maximumFractionDigits ?? 2;
    currencyDigitsCache.set(key, digits);
    return digits;
  } catch {
    return 2;
  }
}

/** Importo in minor unit formattato con Intl nella lingua attiva. */
export function formatMoney(minor: number, currency: string, locale: Locale = getLocale()): string {
  try {
    const tag = numberLocale(locale);
    const digits = currencyDigits(currency, locale);
    const amount = minor / 10 ** digits;
    const key = `${tag}:${currency}:${digits}`;
    let formatter = moneyFormatCache.get(key);
    if (!formatter) {
      formatter = new Intl.NumberFormat(tag, {
        style: "currency",
        currency,
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
        useGrouping: true,
      });
      moneyFormatCache.set(key, formatter);
    }
    return normalized(
      formatter.format(amount),
    );
  } catch {
    return `${minor} ${currency}`;
  }
}

/** Numero con separatori locali; `digits` limita i decimali. */
/** Come `formatNumber`, con il formato scelto dal chiamante (anteprime). */
export function formatNumberWith(
  value: number,
  style: NumberStyle,
  locale: Locale = getLocale(),
  digits = 2,
): string {
  const tag = numberLocale(locale, style);
  const key = `${tag}:${digits}`;
  let formatter = numberFormatCache.get(key);
  if (!formatter) {
    formatter = new Intl.NumberFormat(tag, {
      minimumFractionDigits: 0,
      maximumFractionDigits: digits,
      useGrouping: true,
    });
    numberFormatCache.set(key, formatter);
  }
  return normalized(formatter.format(value));
}

export function formatNumber(
  value: number,
  locale: Locale = getLocale(),
  digits = 2,
): string {
  return formatNumberWith(value, getNumberStyle(), locale, digits);
}

/** Interpreta un numero italiano o inglese senza perdere i decimali. */
export function parseLocalizedNumber(text: string): number | null {
  const trimmed = text.trim().replace(/\s/g, "").replace(/%$/, "");
  if (!trimmed) return null;
  const comma = trimmed.lastIndexOf(",");
  const dot = trimmed.lastIndexOf(".");
  let canonical = trimmed;
  if (comma >= 0 && dot >= 0) {
    canonical = comma > dot ? trimmed.replace(/\./g, "").replace(",", ".") : trimmed.replace(/,/g, "");
  } else if (comma >= 0) {
    canonical = trimmed.replace(",", ".");
  }
  if (!/^-?\d+(\.\d+)?$/.test(canonical)) return null;
  const value = Number(canonical);
  return Number.isFinite(value) ? value : null;
}

/** Decimali già formattati dal server, riallineati alla lingua attiva. */
export function formatDecimalText(text: string, locale: Locale = getLocale(), digits = 4): string {
  const value = parseLocalizedNumber(text);
  return value === null ? text : formatNumber(value, locale, digits);
}

/** Importo decimale (es. prezzo medio) con valuta e precisione del motore. */
export function formatCurrencyText(
  text: string,
  currency: string,
  locale: Locale = getLocale(),
  digits = 4,
): string {
  const value = parseLocalizedNumber(text);
  if (value === null) return text;
  try {
    return normalized(
      new Intl.NumberFormat(numberLocale(locale), {
        style: "currency",
        currency,
        minimumFractionDigits: 2,
        maximumFractionDigits: digits,
        useGrouping: true,
      }).format(value),
    );
  } catch {
    return `${formatNumber(value, locale, digits)} ${currency}`;
  }
}

/** Percentuale da frazione (0,184 -> 18,4 %). */
export function formatPercent(fraction: number, locale: Locale = getLocale(), digits = 1): string {
  const value = formatNumber(fraction * 100, locale, digits);
  return locale === "en" ? `${value}%` : `${value} %`;
}

/** Percentuale già testuale dal server («18,4%») riallineata alla lingua. */
export function formatPercentText(text: string, locale: Locale = getLocale(), digits = 1): string {
  const value = parseLocalizedNumber(text);
  return value === null ? text : formatPercent(value / 100, locale, digits);
}

function dateParts(text: string): { year: number; month: number; day: number } | null {
  const value = text.trim();
  const italian = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(value);
  if (italian) {
    return { day: Number(italian[1]), month: Number(italian[2]), year: Number(italian[3]) };
  }
  const iso = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  if (iso) {
    return { year: Number(iso[1]), month: Number(iso[2]), day: Number(iso[3]) };
  }
  return null;
}

function utcDate(text: string): Date | null {
  const parts = dateParts(text);
  if (!parts) return null;
  const date = new Date(Date.UTC(parts.year, parts.month - 1, parts.day));
  if (
    Number.isNaN(date.getTime()) ||
    date.getUTCFullYear() !== parts.year ||
    date.getUTCMonth() !== parts.month - 1 ||
    date.getUTCDate() !== parts.day
  ) {
    return null;
  }
  return date;
}

/** Data secondo la preferenza scelta (IMP-5): gg/mm/aaaa, ISO o in lettere. */
export function formatDate(text: string, locale: Locale = getLocale()): string {
  return formatDateWith(text, getDateStyle(), locale);
}

/**
 * Data e ora da un istante RFC 3339: data secondo la preferenza, ora locale.
 * Serve agli istanti del motore (per esempio l'ultimo sblocco).
 */
export function formatDateTime(text: string, locale: Locale = getLocale()): string {
  const stamp = new Date(text);
  if (Number.isNaN(stamp.getTime())) return text;
  const year = stamp.getFullYear();
  const month = String(stamp.getMonth() + 1).padStart(2, "0");
  const day = String(stamp.getDate()).padStart(2, "0");
  const date = formatDateWith(`${year}-${month}-${day}`, getDateStyle(), locale);
  const key = `${localeTag(locale)}:time`;
  let formatter = dateTimeCache.get(key);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat(localeTag(locale), {
      hour: "2-digit",
      minute: "2-digit",
    });
    dateTimeCache.set(key, formatter);
  }
  return `${date} · ${normalized(formatter.format(stamp))}`;
}

/** Come `formatDate`, con lo stile scelto dal chiamante (anteprime). */
export function formatDateWith(text: string, style: DateStyle, locale: Locale = getLocale()): string {
  const date = utcDate(text);
  if (!date) return text;
  if (style === "iso") {
    const iso = utcDate(text);
    if (!iso) return text;
    const month = String(iso.getUTCMonth() + 1).padStart(2, "0");
    const day = String(iso.getUTCDate()).padStart(2, "0");
    return `${iso.getUTCFullYear()}-${month}-${day}`;
  }
  if (style === "long") {
    return normalized(
      new Intl.DateTimeFormat(localeTag(locale), {
        day: "numeric",
        month: "long",
        year: "numeric",
        timeZone: "UTC",
      }).format(date),
    );
  }
  const key = `${locale}:date`;
  let formatter = dateFormatCache.get(key);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat(localeTag(locale), {
      day: "2-digit",
      month: "2-digit",
      year: "numeric",
      timeZone: "UTC",
    });
    dateFormatCache.set(key, formatter);
  }
  return normalized(formatter.format(date));
}

/** «novembre 2026» / «November 2026». */
export function formatMonthYear(text: string, locale: Locale = getLocale()): string {
  const date = utcDate(text);
  if (!date) return text;
  const formatted = normalized(
    new Intl.DateTimeFormat(localeTag(locale), {
      month: "long",
      year: "numeric",
      timeZone: "UTC",
    }).format(date),
  );
  return formatted.charAt(0).toLocaleUpperCase(localeTag(locale)) + formatted.slice(1);
}

/** «lunedì 30 novembre 2026»: la data in lettere della testata T1. */
export function formatLongDate(text: string, locale: Locale = getLocale()): string {
  const date = utcDate(text);
  if (!date) return text;
  const formatted = normalized(
    new Intl.DateTimeFormat(localeTag(locale), {
      weekday: "long",
      day: "numeric",
      month: "long",
      year: "numeric",
      timeZone: "UTC",
    }).format(date),
  );
  return formatted.charAt(0).toLocaleUpperCase(localeTag(locale)) + formatted.slice(1);
}

/** «dic 2025» / «Dec 2025» per gli assi dei grafici. */
export function formatMonthShort(text: string, locale: Locale = getLocale()): string {
  const date = utcDate(text);
  if (!date) return text;
  const formatted = normalized(
    new Intl.DateTimeFormat(localeTag(locale), {
      month: "short",
      year: "numeric",
      timeZone: "UTC",
    }).format(date),
  );
  return formatted.charAt(0).toLocaleUpperCase(localeTag(locale)) + formatted.slice(1);
}
