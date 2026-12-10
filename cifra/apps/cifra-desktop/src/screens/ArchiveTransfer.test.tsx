import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { setLocale } from "../lib/i18n";
import { ArchiveTransferPreview } from "./ArchiveTransfer";
import {
  ATTEPRIMA_PIENA,
  ATTEPRIMA_VUOTA,
  TRASFERIMENTO_PIENO,
  TRASFERIMENTO_VUOTO,
} from "./ArchiveTransferFixtures";

beforeEach(() => {
  setLocale("it");
});

test("ARC-3: la pagina mostra le sezioni esportabili e il registro", () => {
  const html = renderToStaticMarkup(<ArchiveTransferPreview data={TRASFERIMENTO_PIENO} />);
  expect(html).toContain("Esporta e importa");
  expect(html).toContain("Come porto i dati su un altro archivio?");
  expect(html).toContain('data-transfer-archive-total="424"');
  expect(html).toContain('data-transfer-exports="2"');
  expect(html.split('<tr data-transfer-section="').length - 1).toBe(8);
  expect(html).toContain('data-transfer-section="entries"');
  expect(html).toContain('data-transfer-section-count="358"');
  // Il registro riporta modalità della chiave, dimensione e impronta.
  expect(html.split('<tr data-transfer-export="').length - 1).toBe(2);
  expect(html).toContain('data-transfer-export-mode="passphrase"');
  expect(html).toContain('data-transfer-export-mode="archive"');
  expect(html).toContain("Chiave del pacchetto");
  expect(html).toContain("180,0 kB");
  expect(html).toContain("8f14e45fceea167a…");
});

test("ARC-3: l'anteprima dichiara nuovi, presenti, conflitti e riferimenti fuori", () => {
  const html = renderToStaticMarkup(
    <ArchiveTransferPreview data={TRASFERIMENTO_VUOTO} preview={ATTEPRIMA_PIENA} />,
  );
  expect(html).toContain('data-transfer-preview-new="411"');
  expect(html).toContain('data-transfer-preview-conflicts="1"');
  expect(html).toContain('data-transfer-preview-card="1"');
  expect(html).toContain('data-transfer-preview-row="entries"');
  expect(html).toContain('data-transfer-preview-new-row="350"');
  expect(html).toContain('data-transfer-preview-orphan-row="4"');
  expect(html).toContain("conflitti di nome");
  expect(html).toContain("Conti: 1 nomi già usati con un altro identificativo.");
  expect(html).toContain("Movimenti: 4 citano conti che non entrano");
});

test("ARC-3: il pacchetto vuoto dice che non c'è nulla da importare", () => {
  const html = renderToStaticMarkup(
    <ArchiveTransferPreview data={TRASFERIMENTO_VUOTO} preview={ATTEPRIMA_VUOTA} />,
  );
  expect(html).toContain('data-transfer-preview-empty="1"');
  expect(html).toContain('data-transfer-preview-new="0"');
  expect(html).toContain("nulla da importare");
  expect(html).toContain('data-transfer-exports-empty="1"');
  expect(html).toContain("Nessuna esportazione registrata in questo archivio.");
  expect(html).toContain('data-transfer-archive-total="0"');
});

test("ARC-3: la pagina dichiara cosa il pacchetto non contiene e la regola", () => {
  const html = renderToStaticMarkup(<ArchiveTransferPreview data={TRASFERIMENTO_PIENO} />);
  expect(html).toContain("Cosa il pacchetto non contiene");
  expect(html).toContain("allegati della cassaforte documenti");
  expect(html).toContain("cronologia delle modifiche");
  expect(html).toContain("solo aggiuntiva: gli elementi già presenti restano");
  expect(html).toContain("Nessun dato in chiaro resta sul disco.");
});

test("ARC-3: ogni sezione ha una riga anche quando l'archivio è vuoto", () => {
  const html = renderToStaticMarkup(<ArchiveTransferPreview data={TRASFERIMENTO_VUOTO} />);
  for (const key of [
    "accounts",
    "categories",
    "payees",
    "entries",
    "securities",
    "lots",
    "valuations",
    "policies",
  ]) {
    expect(html).toContain(`data-transfer-section="${key}"`);
  }
});

test("ARC-3: l'inglese traduce le frasi della pagina", () => {
  setLocale("en");
  const html = renderToStaticMarkup(<ArchiveTransferPreview data={TRASFERIMENTO_PIENO} />);
  expect(html).toContain("Export and import");
  expect(html).toContain("How do I move the data to another archive?");
  expect(html).toContain("Archive key");
  expect(html).toContain("Registered exports");
});
