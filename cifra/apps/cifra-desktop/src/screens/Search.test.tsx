import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { setLocale } from "../lib/i18n";
import { SearchView } from "./Search";
import { RICERCA_PIENA, RICERCA_SENZA_RISULTATI, RICERCA_VUOTA } from "./SearchFixtures";

beforeEach(() => {
  setLocale("it");
});

test("GLO-8: la ricerca mostra i cinque gruppi con i totali", () => {
  const html = renderToStaticMarkup(
    <SearchView data={RICERCA_PIENA} text="enel" ready asOf="10/12/2026" />,
  );
  expect(html).toContain("Ricerca globale");
  expect(html).toContain("Dove sta quella cosa?");
  expect(html).toContain('data-search-total="4"');
  expect(html).toContain('data-search-groups="5"');
  expect(html).toContain('data-search-empty="0"');
  expect(html.split("<section").length - 1).toBeGreaterThanOrEqual(5);
  expect(html).toContain('data-search-group="journal_entry"');
  expect(html).toContain('data-search-group-total="2"');
  expect(html).toContain("Bolletta luce");
  expect(html).toContain("Nessuna riga in questo gruppo.");
  expect(html).toContain("−");
});

test("GLO-8: testo vuoto, nessun risultato e regola dichiarata", () => {
  const empty = renderToStaticMarkup(
    <SearchView data={RICERCA_VUOTA} text="" ready asOf="10/12/2026" />,
  );
  expect(empty).toContain('data-search-empty="1"');
  expect(empty).toContain("Scrivi un testo per cercare");

  const nothing = renderToStaticMarkup(
    <SearchView data={RICERCA_SENZA_RISULTATI} text="zzz" ready asOf="10/12/2026" />,
  );
  expect(nothing).toContain('data-search-no-results="1"');
  expect(nothing).toContain("Nessuna riga contiene «zzz».");

  expect(nothing).toContain("La ricerca cerca lo stesso testo in cinque posti");
  expect(nothing).toContain("Non sono cercati la nota rapida e il diario");
  expect(nothing).toContain("La ricerca legge solo l&#x27;archivio locale");
});

test("GLO-8: l'inglese traduce titolo, gruppi e stati", () => {
  setLocale("en");
  const html = renderToStaticMarkup(
    <SearchView data={RICERCA_PIENA} text="enel" ready asOf="10/12/2026" />,
  );
  expect(html).toContain("Global search");
  expect(html).toContain("Where is that thing?");
  expect(html).toContain("Movements");
  expect(html).toContain("Due dates");
});
