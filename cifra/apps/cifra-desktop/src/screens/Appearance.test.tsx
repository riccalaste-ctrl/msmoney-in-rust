import { beforeEach, describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";

import { Appearance } from "./Appearance";
import { setLocale } from "../lib/i18n";

beforeEach(() => {
  setLocale("it");
});

function render(overrides: Partial<Parameters<typeof Appearance>[0]> = {}) {
  return renderToStaticMarkup(
    <Appearance
      theme="light"
      onTheme={() => {}}
      density="comfortable"
      onDensity={() => {}}
      textSize="normal"
      onTextSize={() => {}}
      dateStyle="it"
      onDateStyle={() => {}}
      numberStyle="it"
      onNumberStyle={() => {}}
      locale="it"
      {...overrides}
    />,
  );
}

describe("Aspetto (IMP-5)", () => {
  test("mostra le cinque scelte con quella attiva premuta", () => {
    const out = render();
    expect(out).toContain('data-appearance-ready="1"');
    for (const option of [
      "theme:light",
      "theme:dark",
      "theme:system",
      "density:comfortable",
      "density:compact",
      "textSize:normal",
      "textSize:large",
      "textSize:xlarge",
      "dateStyle:it",
      "dateStyle:iso",
      "dateStyle:long",
      "numberStyle:it",
      "numberStyle:en",
    ]) {
      expect(out).toContain(`data-appearance-option="${option}"`);
    }
    // `aria-pressed` distingue la scelta attiva.
    expect(out).toContain('aria-pressed="true"');
    expect(out).toContain('aria-pressed="false"');
  });

  test("l'anteprima usa il formato scelto", () => {
    const it = render();
    expect(it).toContain('data-appearance-sample="date">30/11/2026<');
    expect(it).toContain('data-appearance-sample="number">1.234.567,89<');

    const iso = render({ dateStyle: "iso" });
    expect(iso).toContain("2026-11-30");

    const long = render({ dateStyle: "long" });
    expect(long).toContain("30 novembre 2026");

    const en = render({ numberStyle: "en" });
    expect(en).toContain("1,234,567.89");
  });

  test("le note dichiarano che le preferenze restano sul dispositivo", () => {
    const out = render({ theme: "dark", density: "compact", textSize: "large" });
    expect(out).toContain('data-appearance-summary="1"');
    expect(out).toContain("Tema Scuro, densità Compatta, testo Grande");
    expect(out).toContain("restano su questo dispositivo");
    expect(out).toContain("non partono verso la rete");
  });
});
