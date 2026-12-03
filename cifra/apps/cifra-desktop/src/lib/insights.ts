import type { InsightDto } from "../bindings.specta";
import { formatDate, formatMoney, formatPercentText, parseLocalizedNumber } from "./format";
import { tr } from "./i18n";

function splitTitle(title: string): [string, string] | null {
  const index = title.indexOf(": ");
  return index < 0 ? null : [title.slice(0, index), title.slice(index + 2)];
}

function money(amount: { minor: number; currency: string }): string {
  return formatMoney(amount.minor, amount.currency);
}

/** Titolo dell'insight del motore riallineato alla lingua attiva. */
export function insightTitle(insight: InsightDto): string {
  const parts = splitTitle(insight.title);
  if (!parts) return insight.title;
  const [prefix, name] = parts;
  if (prefix === "Addebito ricorrente") return `${tr(prefix)}: ${name}`;
  if (prefix === "Spesa sopra la norma") return `${tr(prefix)}: ${name}`;
  if (prefix === "Concentrazione") return `${tr(prefix)}: ${name}`;
  return insight.title;
}

/** Dettaglio numerico dell'insight, con date e importi nel formato attivo. */
export function insightDetail(insight: InsightDto): string {
  if (insight.kind === "subscription") {
    const match = /^(\d+) addebiti tra (\d{2}\/\d{2}\/\d{4}) e (\d{2}\/\d{2}\/\d{4}), importo medio (.+)$/.exec(
      insight.detail,
    );
    if (match?.[1] && match[2] && match[3]) {
      return tr("{n} addebiti tra {from} e {to}, importo medio {amount}", {
        n: match[1],
        from: formatDate(match[2]),
        to: formatDate(match[3]),
        amount: money(insight.amount),
      });
    }
  }
  if (insight.kind === "anomaly") {
    const match = /^(.+) nel periodo contro una media di (.+)$/.exec(insight.detail);
    if (match?.[1] && match[2]) {
      const [currentText, averageText] = [match[1], match[2]];
      const current = parseLocalizedNumber(currentText.replace(/[^\d.,-]/g, ""));
      const average = parseLocalizedNumber(averageText.replace(/[^\d.,-]/g, ""));
      if (current !== null && average !== null) {
        return tr("{amount} nel periodo contro una media di {average}", {
          amount: formatMoney(Math.round(current * 100), insight.amount.currency),
          average: formatMoney(Math.round(average * 100), insight.amount.currency),
        });
      }
    }
  }
  if (insight.kind === "concentration") {
    const match = /^(.+) del portafoglio$/.exec(insight.detail);
    if (match?.[1]) {
      return tr("{share} del portafoglio", { share: formatPercentText(match[1]) });
    }
  }
  return insight.detail;
}

/** Motivazione deterministica dell'insight, tradotta quando nota. */
export function insightBecause(insight: InsightDto): string {
  return tr(insight.because);
}