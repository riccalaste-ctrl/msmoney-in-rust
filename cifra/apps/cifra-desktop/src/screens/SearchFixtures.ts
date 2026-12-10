import type { SearchDto } from "../bindings.specta";

const REGOLA =
  "La ricerca cerca lo stesso testo in cinque posti dell'archivio: movimenti (nota, beneficiario, categoria), beneficiari, titoli (nome, ticker, ISIN), documenti della cassaforte (titolo, nome del file, nota) e scadenze. Non inventa risultati: se un gruppo è vuoto lo dice con lo zero.";

export const RICERCA_PIENA: SearchDto = {
  text: "enel",
  groups: [
    {
      kind: "journal_entry",
      label: "Movimenti",
      total: 2,
      hits: [
        {
          kind: "journal_entry",
          id: "entry-1",
          title: "Bolletta luce",
          subtitle: "Utenze · Enel Energia",
          date: "2026-12-09",
          amount_minor: -8_450,
          currency: "EUR",
        },
        {
          kind: "journal_entry",
          id: "entry-2",
          title: "Conguaglio",
          subtitle: "Utenze · Enel Energia",
          date: "2026-11-30",
          amount_minor: -2_310,
          currency: "EUR",
        },
      ],
    },
    { kind: "payee", label: "Beneficiari", total: 1, hits: [
      {
        kind: "payee",
        id: "payee-1",
        title: "Enel Energia",
        subtitle: "",
        date: null,
        amount_minor: null,
        currency: null,
      },
    ] },
    { kind: "security", label: "Titoli", total: 0, hits: [] },
    { kind: "vault_document", label: "Documenti", total: 0, hits: [] },
    { kind: "scheduled_item", label: "Scadenze", total: 1, hits: [
      {
        kind: "scheduled_item",
        id: "sched-1",
        title: "Enel Energia rata",
        subtitle: "",
        date: "2027-01-15",
        amount_minor: -4_700,
        currency: "EUR",
      },
    ] },
  ],
  total: 4,
  empty: false,
  no_results: false,
  truncated: false,
  rule: REGOLA,
  missing: ["Non sono cercati la nota rapida e il diario: quelle due pagine non esistono ancora."],
  limit: 20,
};

export const RICERCA_VUOTA: SearchDto = {
  ...RICERCA_PIENA,
  text: "",
  groups: RICERCA_PIENA.groups.map((group) => ({ ...group, total: 0, hits: [] })),
  total: 0,
  empty: true,
  no_results: false,
};

export const RICERCA_SENZA_RISULTATI: SearchDto = {
  ...RICERCA_VUOTA,
  text: "zzz",
  empty: false,
  no_results: true,
};
