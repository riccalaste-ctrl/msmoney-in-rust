import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";

import { setLocale } from "../lib/i18n";
import { FirstRun } from "./FirstRun";

beforeEach(() => {
  setLocale("it");
});

const start = async () => ({ recoveryKey: "", dataDir: "" });
const finish = async () => undefined;

test("GLO-7: il primo avvio mostra i cinque passi e chiede la cartella", () => {
  const html = renderToStaticMarkup(
    <FirstRun defaultFolder="C:\\Users\\utente\\AppData\\Local\\Cifra" onStart={start} onFinish={finish} />,
  );
  expect(html).toContain("Primo avvio");
  expect(html).toContain("Da dove parto?");
  expect(html).toContain('data-first-run-ready="1"');
  for (const step of ["Cartella dati", "Password", "Chiave di recupero", "Valuta base", "Primo conto"]) {
    expect(html).toContain(step);
  }
  expect(html).toContain("Cartella consigliata");
  expect(html).toContain("Scrivi il percorso");
  expect(html).toContain("Nessun account, nessun cloud");
});

test("GLO-7: il passo della chiave mostra la chiave e chiede la conferma", () => {
  const html = renderToStaticMarkup(
    <FirstRun
      defaultFolder="C:\\Cifra"
      initialStep={2}
      initialRecoveryKey="7QK2-9WZM-4H3T"
      onStart={start}
      onFinish={finish}
    />,
  );
  expect(html).toContain("7QK2-9WZM-4H3T");
  expect(html).toContain("Ho copiato o stampato la chiave di recupero");
  expect(html).toContain("Stampa");
  expect(html).toContain("Chiave di recupero");
});

test("GLO-7: la valuta di riferimento offerta è quella dichiarata", () => {
  const html = renderToStaticMarkup(
    <FirstRun
      defaultFolder="C:\\Cifra"
      initialStep={3}
      currencies={["EUR", "USD", "GBP"]}
      onStart={start}
      onFinish={finish}
    />,
  );
  expect(html).toContain('aria-label="Valuta di riferimento"');
  for (const code of ["EUR", "USD", "GBP"]) expect(html).toContain(`value="${code}"`);
});
