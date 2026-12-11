// Anteprima nel browser: nessun Tauri, nessun file reale.
// Serve a guardare e provare tutte le schermate a misura di telefono.
// `api.ts` attiva questo modulo solo in sviluppo; la build di produzione non lo
// contiene.

import { parseLocal } from "./grammar";
import type {
  Account,
  EventView,
  Favorite,
  ImportRow,
  LogEntry,
  Mapping,
  RecurringItem,
  Settings,
} from "./api";

interface MockEvent extends EventView {
  amount_minor: number;
}

interface MockState {
  created: boolean;
  unlocked: boolean;
  password: string | null;
  events: MockEvent[];
  issues: { file: string; reason: string }[];
  accounts: Account[];
  mappings: Mapping[];
  favorites: Favorite[];
  settings: Settings;
  log: LogEntry[];
  recurring: RecurringItem[];
}

const now = (): string => new Date().toISOString();
const ago = (minutes: number): string => new Date(Date.now() - minutes * 60_000).toISOString();

const state: MockState = {
  created: false,
  unlocked: false,
  password: null,
  events: [],
  issues: [],
  accounts: [
    { id: "acc-visa", name: "Carta Visa", detail: "•• 4821" },
    { id: "acc-contanti", name: "Contanti", detail: "portafoglio" },
    { id: "acc-conto", name: "Conto corrente", detail: "IT60 •• 0123" },
  ],
  mappings: [
    { source: "Carta Visa", account_id: "acc-visa" },
    { source: "Carta Mastercard", account_id: null },
    { source: "Contanti", account_id: "acc-contanti" },
    { source: "PayPal", account_id: null },
  ],
  favorites: [
    { id: "fav-caffe", label: "Caffè al bar", amount_minor: -120, currency: "EUR", merchant: "Bar Roma", account_id: "acc-contanti", category: "Bar e caffè" },
    { id: "fav-pranzo", label: "Pranzo", amount_minor: -1200, currency: "EUR", merchant: "Tavola calda", account_id: "acc-contanti", category: "Ristoranti" },
    { id: "fav-benzina", label: "Benzina", amount_minor: -5000, currency: "EUR", merchant: "Distributore", account_id: "acc-visa", category: "Trasporti" },
  ],
  settings: {
    channels: { widget: true, voice: true, text: true, receipt: true, share: true, import: true, watch: false },
    direct_save: false,
    show_widget_data: false,
  },
  log: [
    { id: "log-1", at: ago(240), text: "Vault creato nell'anteprima browser." },
    { id: "log-2", at: ago(180), text: "Coda letta: 2 eventi, 1 file illeggibile." },
  ],
  recurring: [
    { id: "rec-affitto", label: "Affitto", amount_minor: -65000, cadence: "mensile", next_date: "2027-01-01" },
    { id: "rec-netflix", label: "Netflix", amount_minor: -1299, cadence: "mensile", next_date: "2026-12-18" },
    { id: "rec-luce", label: "Bolletta luce", amount_minor: -4500, cadence: "bimestrale", next_date: "2027-01-12" },
  ],
};

function log(text: string): void {
  state.log.unshift({ id: `log-${state.log.length + 1}-${Date.now()}`, at: now(), text });
}

function arg<T>(args: Record<string, unknown> | undefined, snake: string, camel = snake): T | undefined {
  if (!args) return undefined;
  return (args[camel] ?? args[snake]) as T | undefined;
}

function accountName(id: string | null | undefined): string | null {
  if (!id) return null;
  return state.accounts.find((account) => account.id === id)?.name ?? null;
}

function seed(): void {
  if (state.events.length > 0) return;
  state.events = [
    {
      id: "demo-bar-roma",
      amount_minor: -1240,
      currency: "EUR",
      merchant: "Bar Roma",
      source: "widget_quick",
      state: "provisional",
      occurred_at: ago(6),
      account: "Carta Visa",
      category: "Bar e caffè",
    },
    {
      id: "demo-spesa",
      amount_minor: -4790,
      currency: "EUR",
      merchant: "Supermercato",
      source: "receipt",
      state: "provisional",
      occurred_at: ago(190),
      account: "Carta Visa",
      category: "Alimentari",
    },
  ];
  state.issues = [
    {
      file: "2026-12-09T18-22-ab12.cifraev",
      reason: "file manomesso: non si apre con la chiave del vault",
    },
  ];
}

const importSample = [
  { date: "2026-12-08", amount_minor: -1240, merchant: "Bar Roma" },
  { date: "2026-12-07", amount_minor: -3200, merchant: "Farmacia Centrale" },
  { date: "2026-12-06", amount_minor: 145000, merchant: "Stipendio" },
  { date: "2026-12-05", amount_minor: -4790, merchant: "Supermercato" },
  { date: "2026-12-04", amount_minor: -890, merchant: "Edicola" },
  { date: "2026-12-03", amount_minor: -120000, merchant: "Rimborso sconosciuto" },
];

function buildImportRows(): ImportRow[] {
  return importSample.map((row, index) => {
    const duplicate = state.events.some(
      (event) => event.amount_minor === row.amount_minor && (event.merchant ?? "") === row.merchant,
    );
    const suspicious = Math.abs(row.amount_minor) >= 100_000 || row.merchant.startsWith("Rimborso");
    return {
      id: `imp-${index}`,
      date: row.date,
      amount_minor: row.amount_minor,
      currency: "EUR",
      merchant: row.merchant,
      duplicate,
      suspicious,
    };
  });
}

export async function mockInvoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  await new Promise((resolve) => setTimeout(resolve, 80));

  switch (command) {
    case "vault_status":
      return {
        exists: state.created,
        unlocked: state.unlocked,
        path: "anteprima/vault.cifra",
        capture_public: state.created ? "9f3a0c55d1e7b284a6f1c0d8e5b7392c" : null,
      } as T;

    case "create_vault": {
      const password = String(arg(args, "password") ?? "");
      if (password.length < 8) throw new Error("La password deve avere almeno 8 caratteri.");
      state.created = true;
      state.unlocked = true;
      state.password = password;
      seed();
      log("Vault creato.");
      return "CIFRA-RECUPERO-ANTEPRIMA-7Q4M-2K9X-DEMO" as T;
    }

    case "unlock_vault": {
      if (!state.created) throw new Error("Archivio inesistente.");
      if (state.password !== null && String(arg(args, "password") ?? "") !== state.password) {
        throw new Error("Password errata.");
      }
      state.unlocked = true;
      seed();
      log("Vault sbloccato.");
      return undefined as T;
    }

    case "lock_vault":
      state.unlocked = false;
      log("Vault bloccato.");
      return undefined as T;

    case "capture_public_key":
      return "9f3a0c55d1e7b284a6f1c0d8e5b7392c" as T;

    case "parse_text": {
      const text = String(arg(args, "text") ?? "");
      return parseLocal(text) as T;
    }

    case "enqueue_event": {
      if (!state.unlocked) throw new Error("Vault bloccato.");
      const input = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const amount = Number(input.amount_minor ?? 0);
      if (!Number.isFinite(amount) || amount === 0) throw new Error("Importo non valido.");
      const accountId = (input.account_id as string | null | undefined) ?? null;
      state.events.unshift({
        id: `demo-${state.events.length + 1}-${Date.now()}`,
        amount_minor: amount,
        currency: String(input.currency ?? "EUR"),
        merchant: (input.merchant as string | null) ?? null,
        source: String(input.source ?? "text"),
        state: input.final_now === true ? "final" : "provisional",
        occurred_at: String(input.occurred_at ?? now()),
        account: accountName(accountId) ?? (accountId === null ? "Da assegnare" : null),
        category: (input.category as string | null) ?? null,
      });
      log(`Evento in coda: ${input.merchant ?? "senza esercente"} (${input.source}).`);
      return undefined as T;
    }

    case "pending_events":
      if (!state.unlocked) throw new Error("Vault bloccato.");
      return { events: [...state.events], issues: [...state.issues] } as T;

    case "ack_event": {
      const id = String(arg(args, "id") ?? "");
      state.events = state.events.filter((event) => event.id !== id);
      log("Evento confermato e tolto dalla coda.");
      return undefined as T;
    }

    case "queue_clear":
      state.events = [];
      state.issues = [];
      log("Coda svuotata su richiesta.");
      return undefined as T;

    case "accounts_list":
      return [...state.accounts] as T;

    case "account_add": {
      const name = String(arg(args, "name") ?? "").trim();
      if (!name) throw new Error("Nome conto mancante.");
      const account: Account = {
        id: `acc-${state.accounts.length + 1}-${Date.now()}`,
        name,
        detail: String(arg(args, "detail") ?? "").trim(),
      };
      state.accounts.push(account);
      log(`Conto aggiunto: ${account.name}.`);
      return account as T;
    }

    case "source_map":
      return [...state.mappings] as T;

    case "source_assign": {
      const source = String(arg(args, "source") ?? "");
      const accountId = (arg<string | null>(args, "account_id", "accountId") ?? null) || null;
      const existing = state.mappings.find((mapping) => mapping.source === source);
      if (existing) existing.account_id = accountId;
      else state.mappings.push({ source, account_id: accountId });
      log(`Sorgente ${source}: ${accountName(accountId) ?? "da assegnare"}.`);
      return [...state.mappings] as T;
    }

    case "favorites_list":
      return [...state.favorites] as T;

    case "favorite_add": {
      const favorite = (arg<Omit<Favorite, "id">>(args, "favorite") ?? null) as Omit<Favorite, "id"> | null;
      if (!favorite) throw new Error("Preferito non valido.");
      const saved: Favorite = { ...favorite, id: `fav-${state.favorites.length + 1}-${Date.now()}` };
      state.favorites.push(saved);
      log(`Preferito salvato: ${saved.label}.`);
      return [...state.favorites] as T;
    }

    case "favorite_remove": {
      const id = String(arg(args, "id") ?? "");
      state.favorites = state.favorites.filter((favorite) => favorite.id !== id);
      return [...state.favorites] as T;
    }

    case "settings_get":
      return JSON.parse(JSON.stringify(state.settings)) as T;

    case "settings_set": {
      const next = arg<Settings>(args, "settings");
      if (!next) throw new Error("Impostazioni mancanti.");
      state.settings = JSON.parse(JSON.stringify(next)) as Settings;
      log("Impostazioni canali aggiornate.");
      return JSON.parse(JSON.stringify(state.settings)) as T;
    }

    case "event_log":
      return [...state.log] as T;

    case "import_preview":
      return buildImportRows() as T;

    case "import_commit": {
      const ids = (arg<string[]>(args, "ids") ?? []) as string[];
      const rows = buildImportRows().filter((row) => ids.includes(row.id));
      rows.forEach((row) => {
        state.events.unshift({
          id: `imp-${row.id}-${Date.now()}`,
          amount_minor: row.amount_minor,
          currency: row.currency,
          merchant: row.merchant,
          source: "import",
          state: "final",
          occurred_at: new Date(`${row.date}T12:00:00`).toISOString(),
          account: "Carta Visa",
          category: null,
        });
      });
      log(`Importate ${rows.length} righe.`);
      return rows.length as T;
    }

    case "recurring_list":
      return [...state.recurring] as T;

    case "receipt_scan":
      return "BAR ROMA\nVia Nazionale 4\n10/12/2026\nTotale 12,40 EUR" as T;

    default:
      throw new Error(`Comando non disponibile in anteprima: ${command}`);
  }
}
