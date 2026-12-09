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

      // I token editoriali sono usati come testo sul pannello o sull'evidenziatore.
      for (const token of ["--terra", "--inchiostro-blu", "--ocra-testo"]) {
        expect(contrast(tokens[token], tokens["--bg-panel"]), `${theme}: ${token}`).toBeGreaterThanOrEqual(4.5);
      }
      expect(contrast(tokens["--ocra-testo"], tokens["--evidenziatore"]), `${theme}: evidenziatore`).toBeGreaterThanOrEqual(4.5);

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
  test("heatmap: almeno un colore di testo raggiunge 4,5:1", () => {
    const tokens = tokensFor(":root");
    for (let i = 1; i <= 7; i += 1) {
      expect(Math.max(contrast(tokens[`--heat-${i}`], "#1b2321"), contrast(tokens[`--heat-${i}`], "#ffffff"))).toBeGreaterThanOrEqual(4.5);
    }
  });
});

/**
 * Simulazione approssimata (Viénot 1999) per deuteranopia, protanopia e tritanopia.
 * La scala heatmap deve restare leggibile per luminosità, non solo per tinta.
 */
const deficiencies: Record<string, number[][]> = {
  deuteranopia: [[0.29275, 0.70795, -0.0007], [0.293, 0.707, 0], [-0.0206, 0.1381, 0.8825]],
  protanopia: [[0.152, 0.848, 0], [0.115, 0.885, 0], [0, 0, 1]],
  tritanopia: [[1.255, -0.076, -0.179], [-0.078, 0.931, 0.148], [0.004, 0, 0.996]],
};

const linearRgb = (hex: string): [number, number, number] =>
  [1, 3, 5].map(offset => channel(parseInt(hex.slice(offset, offset + 2), 16))) as [number, number, number];
const relative = (linear: [number, number, number]) => 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2];
/** Luminanza relativa simulata: la matrice Viénot lavora in RGB lineare. */
const simulate = (matrix: number[][], hex: string): number => {
  const rgb = linearRgb(hex);
  return relative(matrix.map(row => row.reduce((sum, weight, i) => sum + weight * rgb[i], 0)) as [number, number, number]);
};
const ratio = (a: number, b: number) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
const lStar = (value: number) => (value > 0.008856 ? 116 * Math.cbrt(value) - 16 : 903.3 * value);

describe("scala heatmap in daltonismo", () => {
  const tokens = tokensFor(":root");
  const steps = Array.from({ length: 7 }, (_, i) => tokens[`--heat-${i + 1}`]);
  for (const [name, matrix] of Object.entries(deficiencies)) {
    test(`${name}: passi distinguibili e testo leggibile`, () => {
      const simulated = steps.map(step => simulate(matrix, step));
      for (let i = 1; i < simulated.length; i += 1) {
        expect(Math.abs(lStar(simulated[i]) - lStar(simulated[i - 1])), `${name}: passo ${i}`).toBeGreaterThanOrEqual(8);
      }
      const ink = relative(linearRgb("#1b2321"));
      const paper = relative(linearRgb("#ffffff"));
      for (const step of simulated) {
        expect(Math.max(ratio(ink, step), ratio(paper, step)), `${name}: testo`).toBeGreaterThanOrEqual(4.5);
      }
    });
  }
});

describe("stili dei template editoriali", () => {
  test("nessuna dimensione tipografica o spaziatura in px liberi", () => {
    const editorial = readFileSync(join(import.meta.dir, "../components/EditorialTemplates.css"), "utf8");
    const declared = editorial.slice(0, editorial.indexOf("@media"));
    const literal = declared.match(/(?:padding|margin|gap|font-size|line-height)(?:[a-z-]*)?:\s*[^;]*\d+px/g) ?? [];
    expect(literal, literal.join(" | ")).toEqual([]);
  });
});
