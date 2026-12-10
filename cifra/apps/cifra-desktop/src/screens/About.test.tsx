import { beforeEach, describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { renderToStaticMarkup } from "react-dom/server";

import { About } from "./About";
import { setLocale } from "../lib/i18n";
import sbom from "../generated/sbom.json";

beforeEach(() => {
  setLocale("it");
});

const manifest = JSON.parse(
  readFileSync(join(import.meta.dir, "..", "..", "package.json"), "utf8"),
) as { version: string };

describe("Informazioni (IMP-7)", () => {
  test("la versione in pagina è quella del manifest", () => {
    const out = renderToStaticMarkup(<About />);
    expect(out).toContain(`data-about-version="${manifest.version}"`);
    expect(out).toContain(manifest.version);
  });

  test("i conteggi vengono dall'SBOM generato dai file del progetto", () => {
    const out = renderToStaticMarkup(<About />);
    expect(out).toContain(`data-about-components="${sbom.totals.components}"`);
    expect(out).toContain(`${sbom.totals.components} componenti di terze parti`);
    // La distinta vera è nella scheda «SBOM»: qui bastano i totali dichiarati.
    expect(sbom.totals.rust + sbom.totals.npm).toBe(sbom.totals.components);
    expect(sbom.generated_at).toMatch(/^\d{4}-\d{2}-\d{2}$/);
  });

  test("la scheda dichiara le licenze misurate e quelle da verificare", () => {
    const out = renderToStaticMarkup(<About />);
    expect(out).toContain('data-about-licenses="1"');
    expect(out).toContain("Licenze di terze parti");
    const top = sbom.licenses[0]!;
    expect(out).toContain(top.id);
    expect(out).toContain(`>${top.count}<`);
    if (sbom.totals.missing > 0) {
      expect(out).toContain("da verificare");
      expect(out).toContain(`${sbom.totals.missing} la cache locale non contiene il file`);
    }
  });

  test("la scheda offre le tre sezioni e la distinta viene dall'SBOM", () => {
    const out = renderToStaticMarkup(<About />);
    // La scheda mostra una sezione per volta: le altre due sono schede vere,
    // e i loro dati esistono già nel file generato.
    for (const label of ["Licenze di terze parti", "SBOM", "Come si rigenera"]) {
      expect(out).toContain(label);
    }
    const react = sbom.components.find((component) => component.name === "react");
    expect(react).toBeDefined();
    expect(react?.version).toBeTruthy();
    expect(sbom.sources).toContain("Cargo.lock");
    expect(sbom.generator).toBe("scripts/generate-sbom.mjs");
  });
});
