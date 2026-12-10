import type { TransferCountDto, TransferDto, TransferPreviewDto } from "../bindings.specta";

const ARCHIVE: TransferCountDto[] = [
  { key: "accounts", label: "Conti", count: 6 },
  { key: "categories", label: "Categorie", count: 24 },
  { key: "payees", label: "Beneficiari", count: 12 },
  { key: "entries", label: "Movimenti", count: 358 },
  { key: "securities", label: "Strumenti", count: 8 },
  { key: "lots", label: "Lotti", count: 11 },
  { key: "valuations", label: "Valutazioni", count: 3 },
  { key: "policies", label: "Polizze", count: 2 },
];

export const TRASFERIMENTO_PIENO: TransferDto = {
  as_of: "10/12/2026",
  base: "EUR",
  archive: ARCHIVE,
  exports: [
    {
      id: "0192a0c4-2d51-7c33-9d1f-1a2b3c4d5e60",
      created_at: "10/12/2026",
      key_mode: "archive",
      file_name: "cifra-2026-12-10.cifraexp",
      size_bytes: 184_320,
      sha256: "8f14e45fceea167a5a36dedd4bea2543b3b0a1c9b0d1e2f3a4b5c6d7e8f90112",
      counts: ARCHIVE,
    },
    {
      id: "0192a0c4-2d51-7c33-9d1f-1a2b3c4d5e61",
      created_at: "03/11/2026",
      key_mode: "passphrase",
      file_name: "prima-del-restauro.cifraexp",
      size_bytes: 176_128,
      sha256: "c9f0f895fb98ab9159f51fd0297e236d31f0c1d2e3b4a5968778695a4b3c2d1e",
      counts: ARCHIVE,
    },
  ],
  rule:
    "Il pacchetto è un file JSON sigillato: contiene conti, categorie, beneficiari, movimenti, strumenti, lotti, valutazioni e polizze con i loro identificativi. L'importazione è solo aggiuntiva: gli elementi già presenti restano com'erano e i nomi già usati con un altro identificativo vengono saltati e dichiarati. Ogni importazione è un solo passo di annullamento, perché passa dalla foto dell'archivio.",
  max_bytes: 67_108_864,
  missing: [
    "impostazioni e preferenze dell'app",
    "prezzi di mercato e cambi scaricati",
    "allegati della cassaforte documenti",
    "cronologia delle modifiche",
    "password dell'archivio e chiave dell'archivio",
  ],
};

export const TRASFERIMENTO_VUOTO: TransferDto = {
  ...TRASFERIMENTO_PIENO,
  archive: ARCHIVE.map((count) => ({ ...count, count: 0 })),
  exports: [],
};

export const ATTEPRIMA_PIENA: TransferPreviewDto = {
  as_of: "10/12/2026",
  file_name: "pacchetto",
  key_mode: "passphrase",
  created_at: "10/12/2026",
  sha256: "d3b07384d113edec49eaa6238ad5ff00b1a2c3d4e5f60718293a4b5c6d7e8f90",
  sections: [
    { key: "accounts", label: "Conti", total: 6, new: 4, existing: 1, by_name: 1, orphan: 0 },
    { key: "categories", label: "Categorie", total: 24, new: 24, existing: 0, by_name: 0, orphan: 0 },
    { key: "payees", label: "Beneficiari", total: 12, new: 11, existing: 1, by_name: 0, orphan: 0 },
    { key: "entries", label: "Movimenti", total: 358, new: 350, existing: 4, by_name: 0, orphan: 4 },
    { key: "securities", label: "Strumenti", total: 8, new: 8, existing: 0, by_name: 0, orphan: 0 },
    { key: "lots", label: "Lotti", total: 11, new: 9, existing: 0, by_name: 0, orphan: 2 },
    { key: "valuations", label: "Valutazioni", total: 3, new: 3, existing: 0, by_name: 0, orphan: 0 },
    { key: "policies", label: "Polizze", total: 2, new: 2, existing: 0, by_name: 0, orphan: 0 },
  ],
  total: 424,
  new: 411,
  existing: 6,
  conflicts: 1,
  warnings: [
    "Conti: 1 nomi già usati con un altro identificativo. Restano quelli in archivio.",
    "Movimenti: 4 citano conti che non entrano (già presenti con altro identificativo o assenti). Restano fuori.",
    "Lotti: 2 citano conti o strumenti che non entrano. Restano fuori.",
  ],
  empty: false,
  content_base64: "",
};

export const ATTEPRIMA_VUOTA: TransferPreviewDto = {
  ...ATTEPRIMA_PIENA,
  sections: [],
  total: 0,
  new: 0,
  existing: 0,
  conflicts: 0,
  warnings: ["Il pacchetto non contiene elementi: non c'è nulla da importare."],
  empty: true,
};
