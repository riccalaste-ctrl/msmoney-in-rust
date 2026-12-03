import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

/** Token del Sankey misurati: testo, focus, stato negativo e nodi (1.4.3/1.4.11). */
const css = readFileSync(join(import.meta.dir, "../styles/main.css"), "utf8");

function tokensFor(selector: string): Record<string, string> {
  const start = css.indexOf(selector);
  const open = css.indexOf("{", start);
  const close = css.indexOf("}", open);
  expect(start).toBeGreaterThanOrEqual(0);
  expect(open).toBeGreaterThan(start);
  expect(close).toBeGreaterThan(open);
  const body = css.slice(open + 1, close);
  const tokens: Record<string, string> = {};
  for (const match of body.matchAll(/(--[a-z0-9-]+):\s*(#[0-9a-fA-F]{6})/g)) {
    tokens[match[1]] = match[2];
  }
  return tokens;
}

function channel(value: number): number {
  const c = value / 255;
  return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
}

function luminance(hex: string): number {
  return (
    0.2126 * channel(parseInt(hex.slice(1, 3), 16)) +
    0.7152 * channel(parseInt(hex.slice(3, 5), 16)) +
    0.0722 * channel(parseInt(hex.slice(5, 7), 16))
  );
}

function contrast(a: string, b: string): number {
  const first = luminance(a);
  const second = luminance(b);
  return (Math.max(first, second) + 0.05) / (Math.min(first, second) + 0.05);
}

const themes: [string, string][] = [
  ["chiaro", ":root"],
  ["scuro", '[data-theme="dark"]'],
];

describe("contrasto dei token del Sankey", () => {
  for (const [theme, selector] of themes) {
    test(`${theme}: testo e grafica raggiungono la soglia WCAG`, () => {
      const tokens = tokensFor(selector);
      const panel = tokens["--bg-panel"];
      expect(panel).toBeDefined();
      // 1.4.3: etichette dei nodi e riga di scala.
      expect(contrast(tokens["--text-secondary"], panel)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(tokens["--text-muted"], panel)).toBeGreaterThanOrEqual(4.5);
      // 1.4.3: legenda del disavanzo, valori positivi e negativi.
      expect(contrast(tokens["--pos"], panel)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(tokens["--neg"], panel)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(tokens["--warn"], panel)).toBeGreaterThanOrEqual(4.5);
      // 1.4.11: anello di focus e riempimenti dei nodi.
      expect(contrast(tokens["--brand-600"], panel)).toBeGreaterThanOrEqual(3);
      for (let index = 1; index <= 8; index += 1) {
        expect(contrast(tokens[`--cat-${index}`], panel)).toBeGreaterThanOrEqual(3);
      }
    });
  }
});
