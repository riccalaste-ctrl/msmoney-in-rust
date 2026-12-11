// Copia di anteprima della grammatica di `cifra-mobile-core/src/grammar.rs`.
// Vive solo nel browser di sviluppo (mock): nell'app vera il testo passa dal
// comando Tauri `parse_text`, che usa il core Rust con i suoi test.

export interface Parsed {
  amount_minor: number;
  currency: string;
  merchant: string | null;
  account_hint: string | null;
  category_hint: string | null;
  occurred_at: string;
  income: boolean;
  raw: string;
}

const INCOME_WORDS = ["stipendio", "accredito", "accredit", "entrata", "rimborso", "incasso"];
const ACCOUNT_WORDS: [string, string][] = [
  ["visa", "Carta Visa"],
  ["mastercard", "Carta Mastercard"],
  ["maestro", "Carta Maestro"],
  ["bancomat", "Bancomat"],
  ["paypal", "PayPal"],
  ["contanti", "Contanti"],
];
const CATEGORIES: [string, string][] = [
  ["bar", "Bar e caffè"],
  ["caffè", "Bar e caffè"],
  ["caffe", "Bar e caffè"],
  ["supermercato", "Alimentari"],
  ["spesa", "Alimentari"],
  ["benzina", "Trasporti"],
  ["taxi", "Trasporti"],
  ["farmacia", "Salute"],
];
const STOPWORDS = new Set([
  "il", "lo", "la", "i", "gli", "le", "un", "uno", "una", "di", "da", "al", "alla",
  "del", "della", "con", "per", "e", "a", "in", "su", "ieri", "oggi", "carta", "totale",
  "importo", "pagato", "speso", "via", "pagamento", "bonifico", "acquisto",
]);
const CURRENCY_WORDS = new Set(["euro", "eur", "usd", "chf", "gbp", "dollari", "sterline", "franchi"]);

function parseAmount(token: string): number | null {
  const cleaned = token.replace(/[^0-9.,]/g, "");
  if (!/[0-9]/.test(cleaned)) return null;
  let normalized = cleaned;
  if (normalized.includes(",") && normalized.includes(".")) normalized = normalized.replace(/\./g, "");
  normalized = normalized.replace(",", ".");
  const value = Number(normalized);
  return Number.isFinite(value) ? value : null;
}

function currencyOf(text: string, fallback: string): string {
  const lower = text.toLowerCase();
  if (lower.includes("€") || lower.includes("euro") || lower.includes("eur")) return "EUR";
  if (lower.includes("$") || lower.includes("dollari") || lower.includes("usd")) return "USD";
  if (lower.includes("chf") || lower.includes("franchi")) return "CHF";
  if (lower.includes("£") || lower.includes("gbp") || lower.includes("sterline")) return "GBP";
  return fallback;
}

function relativeDate(text: string, now: Date): Date | null {
  const lower = text.toLowerCase();
  const day = 86_400_000;
  if (lower.includes("l'altro ieri") || lower.includes("altroieri")) return new Date(now.getTime() - 2 * day);
  if (lower.includes("ieri")) return new Date(now.getTime() - day);
  if (lower.includes("oggi")) return new Date(now.getTime());
  for (const token of text.split(/\s+/)) {
    const cleaned = token.replace(/^[^0-9]+|[^0-9]+$/g, "");
    const parts = cleaned.split(/[/-]/).filter(Boolean);
    if (parts.length === 2) {
      const d = new Date(now.getFullYear(), Number(parts[1]) - 1, Number(parts[0]), 12);
      if (!Number.isNaN(d.getTime())) return d;
    }
    if (parts.length === 3) {
      const d = new Date(Number(parts[2]), Number(parts[1]) - 1, Number(parts[0]), 12);
      if (!Number.isNaN(d.getTime())) return d;
    }
  }
  return null;
}

export function parseLocal(raw: string, now = new Date(), defaultCurrency = "EUR"): Parsed {
  const text = raw.trim();
  if (text === "") throw new Error("testo vuoto");

  const tokens = text.split(/\s+/);
  let amount: number | null = null;
  let amountIndex = -1;
  let bestScore = -1;
  tokens.forEach((token, index) => {
    if (token.includes("/") || token.includes("-")) return;
    const value = parseAmount(token);
    if (value === null) return;
    let score = 1;
    if (token.includes(",") || token.includes(".")) score += 1;
    const previous = index > 0 ? tokens[index - 1].toLowerCase() : "";
    const next = (tokens[index + 1] ?? "").toLowerCase();
    if (["totale", "importo", "speso", "pagato"].includes(previous)) score += 2;
    if (["€", "euro", "eur", "usd", "chf", "gbp"].some((word) => next.includes(word))) score += 2;
    if (score >= bestScore) {
      bestScore = score;
      amount = value;
      amountIndex = index;
    }
  });
  if (amount === null) throw new Error("importo non riconosciuto");

  const lower = text.toLowerCase();
  const income = INCOME_WORDS.some((word) => lower.includes(word));

  const merchantWords: string[] = [];
  text.split(/\s+/).forEach((token, index) => {
    if (index === amountIndex) return;
    const clean = token.replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, "");
    if (!clean) return;
    const word = clean.toLowerCase();
    if (STOPWORDS.has(word) || CURRENCY_WORDS.has(word)) return;
    if (ACCOUNT_WORDS.some(([key]) => word.includes(key))) return;
    if (parseAmount(clean) !== null) return;
    merchantWords.push(clean);
  });

  const merchant = merchantWords.length
    ? merchantWords.join(" ").slice(0, 120).replace(/^./u, (c) => c.toUpperCase())
    : null;
  const accountHint = ACCOUNT_WORDS.find(([key]) => lower.includes(key))?.[1] ?? null;
  const categoryHint = CATEGORIES.find(([key]) => lower.includes(key))?.[1] ?? null;
  const minor = Math.round(amount * 100);

  return {
    amount_minor: income ? Math.abs(minor) : -Math.abs(minor),
    currency: currencyOf(text, defaultCurrency),
    merchant,
    account_hint: accountHint,
    category_hint: categoryHint,
    occurred_at: (relativeDate(text, now) ?? now).toISOString(),
    income,
    raw: text,
  };
}
