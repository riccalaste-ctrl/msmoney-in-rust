import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { setLocale } from "../lib/i18n";
import { ChronologyPreview } from "./Chronology";
import { CRONOLOGIA_FILTRATA_VUOTA, CRONOLOGIA_PIENA, CRONOLOGIA_VUOTA } from "./ChronologyFixtures";

beforeEach(() => {
  setLocale("it");
});

test("ARC-4: la cronologia mostra le modifiche del registro", () => {
  const html = renderToStaticMarkup(<ChronologyPreview data={CRONOLOGIA_PIENA} />);
  expect(html).toContain("Cronologia modifiche");
  expect(html).toContain("Chi ha cambiato cosa e quando?");
  expect(html).toContain('data-chronology-records="6"');
  expect(html).toContain('data-chronology-inserts="4"');
  expect(html).toContain('data-chronology-updates="1"');
  expect(html).toContain('data-chronology-deletes="1"');
  expect(html).toContain('data-chronology-days="3"');
  expect(html).toContain('data-chronology-recorded="6"');
  expect(html.split('<tr data-chronology-row="').length - 1).toBe(6);
  expect(html).toContain('data-chronology-row-op="delete"');
  expect(html).toContain('data-chronology-row-entity="journal_entry"');
  expect(html).toContain("Spesa Enel Energia");
  expect(html).toContain("6c1e0d2a");
});

test("ARC-4: i riepiloghi per giorno e per entità restano leggibili", () => {
  const html = renderToStaticMarkup(<ChronologyPreview data={CRONOLOGIA_PIENA} />);
  expect(html.split("<tr data-chronology-day=").length - 1).toBe(3);
  expect(html).toContain('data-chronology-day-total="2"');
  // Le sette entità note restano in tavola anche a zero.
  expect(html.split("<tr data-chronology-entity=").length - 1).toBe(7);
  expect(html).toContain('data-chronology-entity-total="0"');
  expect(html).toContain("Profilo investitore");
  expect(html).toContain('data-chronology-entity-total="3"');
});

test("ARC-4: la pagina dichiara il vuoto e il filtro senza risultati", () => {
  const empty = renderToStaticMarkup(<ChronologyPreview data={CRONOLOGIA_VUOTA} />);
  expect(empty).toContain('data-chronology-empty="1"');
  expect(empty).toContain('data-chronology-records="0"');
  expect(empty).toContain("Il registro è vuoto: nessuna modifica è stata ancora scritta in questo archivio.");
  expect(empty).toContain('data-chronology-days-empty="1"');
  expect(empty).not.toContain("data-chronology-row=");

  const filtered = renderToStaticMarkup(<ChronologyPreview data={CRONOLOGIA_FILTRATA_VUOTA} />);
  expect(filtered).toContain('data-chronology-filtered-empty="1"');
  expect(filtered).toContain("Nessuna modifica corrisponde ai filtri scelti.");
});

test("ARC-4: la regola, le lacune e il banner sono in pagina", () => {
  const html = renderToStaticMarkup(<ChronologyPreview data={CRONOLOGIA_PIENA} />);
  expect(html).toContain("Come si legge");
  expect(html).toContain("Le finestre di tempo si contano");
  expect(html).toContain("categorie, beneficiari, valutazioni, polizze e documenti della cassaforte non scrivono ancora una riga");
  expect(html).toContain("Il ripristino di una versione non è in questa pagina");
  expect(html).toContain("Il registro è in sola aggiunta e vive dentro il file cifrato");
  expect(html).toContain('data-chronology-filter-days="30"');
});

test("ARC-4: l'inglese traduce le frasi della pagina", () => {
  setLocale("en");
  const html = renderToStaticMarkup(<ChronologyPreview data={CRONOLOGIA_PIENA} />);
  expect(html).toContain("Change history");
  expect(html).toContain("Who changed what, and when?");
  expect(html).toContain("Insertions");
  expect(html).toContain("Changes by day");
  expect(html).toContain("Entry (3)");
});
