import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { setLocale } from "../lib/i18n";
import { DocumentVaultPreview } from "./DocumentVault";
import { VAULT_PIENA, VAULT_VUOTA } from "./DocumentVaultFixtures";

beforeEach(() => {
  setLocale("it");
});

test("ARC-2: la cassaforte piena mostra i cinque documenti e i loro stati", () => {
  const html = renderToStaticMarkup(<DocumentVaultPreview data={VAULT_PIENA} />);
  expect(html).toContain("Cassaforte documenti");
  expect(html).toContain("Dove sono contratti, polizze, rogiti?");
  expect(html).toContain('data-vault-count="5"');
  expect(html).toContain('data-vault-expired="1"');
  expect(html).toContain('data-vault-expiring="1"');
  expect(html).toContain('data-vault-unlinked="1"');
  expect(html).toContain('data-vault-bytes="2090000"');
  expect(html.split("data-vault-row=").length - 1).toBe(5);
  expect(html).toContain('data-vault-row-status="expired"');
  expect(html).toContain('data-vault-row-status="expiring"');
  expect(html).toContain('data-vault-row-status="undated"');
  // Il collegamento risolto arriva dal motore, non dal testo libero.
  expect(html).toContain("Vita — Prova Vita");
  expect(html).toContain("1,99 MB");
  expect(html).toContain("limite 5,00 MB per file");
  expect(html).toContain("Senza data di scadenza: 1 documenti.");
});

test("ARC-2: la cassaforte vuota dichiara il vuoto e non inventa righe", () => {
  const html = renderToStaticMarkup(<DocumentVaultPreview data={VAULT_VUOTA} />);
  expect(html).toContain('data-vault-empty="1"');
  expect(html).toContain('data-vault-count="0"');
  expect(html).not.toContain("data-vault-row=");
  expect(html).toContain("La cassaforte è vuota: allega un contratto, una polizza o un rogito.");
  expect(html).toContain("Nessun documento scaduto o in scadenza nei prossimi 60 giorni.");
  expect(html).toContain("La cassaforte è vuota: nessun contratto, polizza o rogito è stato allegato.");
});

test("ARC-2: ogni tipo ha una riga anche a zero (forma stabile della tavola)", () => {
  const html = renderToStaticMarkup(<DocumentVaultPreview data={VAULT_VUOTA} />);
  for (const kind of ["contract", "policy", "deed", "certificate", "tax", "other"]) {
    expect(html).toContain(`data-vault-kind="${kind}"`);
  }
});

test("ARC-2: l'inglese traduce le frasi della pagina", () => {
  setLocale("en");
  const html = renderToStaticMarkup(<DocumentVaultPreview data={VAULT_PIENA} />);
  expect(html).toContain("Document vault");
  expect(html).toContain("Where are contracts, policies and deeds?");
  expect(html).toContain("Expired");
  expect(html).toContain("Space used");
});
