import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

/** Token UI misurati: testo (1.4.3) e grafica (1.4.11). */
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

const textTokens = ["--text-primary", "--text-secondary", "--text-muted"];
const surfaces = ["--bg-base", "--bg-panel", "--bg-raised"];
const graphicTokens = ["--brand-600", "--pos", "--neg", "--warn", "--info"];

describe("contrasto dei token UI", () => {
  for (const [theme, selector] of themes) {
    test(`${theme}: testo e grafica raggiungono la soglia WCAG`, () => {
      const tokens = tokensFor(selector);
      expect(tokens["--bg-panel"]).toBeDefined();

      for (const surface of surfaces) {
        for (const text of textTokens) {
          expect(
            contrast(tokens[text], tokens[surface]),
            `${theme}: ${text} su ${surface}`,
          ).toBeGreaterThanOrEqual(4.5);
        }
      }

      // La selezione della palette usa testo primario/secondario su brand-soft.
      expect(contrast(tokens["--text-primary"], tokens["--brand-100"])).toBeGreaterThanOrEqual(4.5);
      expect(contrast(tokens["--text-secondary"], tokens["--brand-100"])).toBeGreaterThanOrEqual(4.5);

      // Azione primaria e stato positivo/negativo anche come testo.
      expect(contrast(tokens["--on-brand"], tokens["--brand-600"])).toBeGreaterThanOrEqual(4.5);
      for (const status of ["--pos", "--neg", "--warn", "--info"]) {
        expect(contrast(tokens[status], tokens["--bg-panel"]), `${theme}: ${status}`).toBeGreaterThanOrEqual(4.5);
      }

      // Anello di focus, nodi del Sankey e barre: soglia grafica 3:1.
      expect(contrast(tokens["--brand-600"], tokens["--bg-panel"])).toBeGreaterThanOrEqual(3);
      expect(contrast(tokens["--brand-700"], tokens["--brand-100"])).toBeGreaterThanOrEqual(3);
      for (const graphic of graphicTokens) {
        expect(contrast(tokens[graphic], tokens["--bg-panel"]), `${theme}: ${graphic}`).toBeGreaterThanOrEqual(3);
      }
      for (let index = 1; index <= 8; index += 1) {
        expect(
          contrast(tokens[`--cat-${index}`], tokens["--bg-panel"]),
          `${theme}: --cat-${index}`,
        ).toBeGreaterThanOrEqual(3);
      }
    });
  }
});
