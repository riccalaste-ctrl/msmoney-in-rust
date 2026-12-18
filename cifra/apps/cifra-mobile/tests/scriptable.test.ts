import { afterAll, describe, expect, test } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

/// Snapshot reale prodotto dai test Rust (`SCRIPTABLE_JSON=...`). Se esiste
/// CIFRA_SCRIPTABLE_FIXTURE, il test usa quel file per verificare lo snapshot
/// appena generato dall'app.
const FALLBACK_SNAPSHOT = {
  version: 1,
  level: "completo",
  generated_at: "2026-12-15T19:34:29.323525600+00:00",
  as_of: "2026-03-01",
  currency: "EUR",
  liquidity: {
    total_minor: 1248500,
    total_text: "12.485,00 €",
    accounts: [
      {
        name: "Conto risparmio",
        balance_minor: 900000,
        balance_text: "9.000,00 €",
        transaction_count: 1,
        selected: true,
      },
      {
        name: "Conto principale",
        balance_minor: 348500,
        balance_text: "3.485,00 €",
        transaction_count: 3,
        selected: false,
      },
      {
        name: "Contanti",
        balance_minor: 0,
        balance_text: "0,00 €",
        transaction_count: 0,
        selected: false,
      },
    ],
    preferred: ["Conto risparmio"],
  },
  portfolio: {
    value_minor: 50000,
    value_text: "500,00 €",
    gain_minor: 0,
    gain_text: "0,00 €",
    gain_pct: "0,0%",
    holdings: [
      {
        name: "ETF test",
        ticker: "TST",
        quantity: "5",
        price: "100",
        currency: "EUR",
        value_minor: 50000,
        value_text: "500,00 €",
        weight: "1",
      },
    ],
    series: [
      { date: "2026-01-25", value_minor: 0 },
      { date: "2026-02-01", value_minor: 0 },
      { date: "2026-02-08", value_minor: 0 },
      { date: "2026-02-15", value_minor: 50000 },
      { date: "2026-02-22", value_minor: 50000 },
      { date: "2026-03-01", value_minor: 50000 },
    ],
    empty: false,
  },
};

function loadSnapshot(): any {
  const fixture = process.env.CIFRA_SCRIPTABLE_FIXTURE;
  if (fixture && existsSync(fixture)) {
    return JSON.parse(readFileSync(fixture, "utf8"));
  }
  return JSON.parse(JSON.stringify(FALLBACK_SNAPSHOT));
}

const root = join(import.meta.dir, "..");
const scriptableDir = join(root, "scriptable");
const tempDir = mkdtempSync(join(tmpdir(), "cifra-scriptable-"));
let scriptRun = 0;

afterAll(() => {
  rmSync(tempDir, { recursive: true, force: true });
});

type MockState = {
  payload: any;
  snapshotMode: "ok" | "fail" | "401";
  yahooMode: "ok" | "fail";
  yahooPrices: Record<string, number>;
  yahooCurrency: string;
  yahooRequests: string[];
  files: Map<string, string>;
  config: { runsInWidget: boolean; widgetFamily: string; widgetParameter: string | null };
  widget: any;
  dynamicColors: number;
  completed: boolean;
};

function collectTexts(container: any): string[] {
  const out: string[] = [];
  for (const item of container.items || []) {
    if (typeof item.text === "string") out.push(item.text);
    else if (Array.isArray(item.items)) out.push(...collectTexts(item));
  }
  return out;
}

function collectImages(container: any): number {
  let count = 0;
  for (const item of container.items || []) {
    if (item.kind === "image") count++;
    else if (Array.isArray(item.items)) count += collectImages(item);
  }
  return count;
}

function installMock(state: MockState): void {
  class MockColor {
    hex: string;
    alpha: number;
    dynamic: boolean;
    constructor(hex: string, alpha = 1) {
      this.hex = hex;
      this.alpha = alpha;
      this.dynamic = false;
    }
    static dynamic(light: MockColor, dark: MockColor): MockColor {
      state.dynamicColors++;
      const value = new MockColor(light.hex, light.alpha);
      value.dynamic = true;
      (value as any).light = light;
      (value as any).dark = dark;
      return value;
    }
  }
  class MockFont {
    size: number;
    bold: boolean;
    constructor(size: number, bold: boolean) {
      this.size = size;
      this.bold = bold;
    }
    static systemFont(size: number) {
      return new MockFont(size, false);
    }
    static boldSystemFont(size: number) {
      return new MockFont(size, true);
    }
    static semiboldMonospacedSystemFont(size: number) {
      return new MockFont(size, true);
    }
  }
  class MockSize {
    width: number;
    height: number;
    constructor(width: number, height: number) {
      this.width = width;
      this.height = height;
    }
  }
  class MockRect {
    x: number;
    y: number;
    width: number;
    height: number;
    constructor(x: number, y: number, width: number, height: number) {
      this.x = x;
      this.y = y;
      this.width = width;
      this.height = height;
    }
  }
  class MockGradient {
    colors: any[] = [];
    locations: number[] = [];
  }
  class MockText {
    kind = "text";
    text: string;
    font: any = null;
    textColor: any = null;
    lineLimit: number | null = null;
    minimumScaleFactor = 1;
    constructor(text: string) {
      this.text = text;
    }
  }
  class MockStack {
    items: any[] = [];
    backgroundColor: any = null;
    cornerRadius = 0;
    size: any = null;
    layoutHorizontally() {}
    layoutVertically() {}
    addText(text: string) {
      const item = new MockText(text);
      this.items.push(item);
      return item;
    }
    addStack() {
      const stack = new MockStack();
      this.items.push(stack);
      return stack;
    }
    addSpacer() {
      this.items.push({ kind: "spacer" });
    }
    addImage(image: any) {
      const item = { kind: "image", image, imageSize: null as any };
      this.items.push(item);
      return item;
    }
  }
  class MockWidget extends MockStack {
    url = "";
    refreshAfterDate: any = null;
    backgroundGradient: any = null;
    padding: number[] = [];
    setPadding(...values: number[]) {
      this.padding = values;
    }
    addSpacer() {
      this.items.push({ kind: "spacer" });
    }
    presentSmall() {
      return Promise.resolve();
    }
    presentMedium() {
      return Promise.resolve();
    }
    presentLarge() {
      return Promise.resolve();
    }
    presentExtraLarge() {
      return Promise.resolve();
    }
  }
  class MockDrawContext {
    size: any = null;
    opaque = true;
    respectScreenScale = false;
    setStrokeColor() {}
    setLineWidth() {}
    moveToPoint() {}
    addLineToPoint() {}
    strokePath() {}
    setFillColor() {}
    fillRect() {}
    getImage() {
      return { kind: "image" };
    }
  }
  class MockRequest {
    url: string;
    timeoutInterval = 0;
    headers: Record<string, string> = {};
    response: { statusCode: number } | null = null;
    constructor(url: string) {
      this.url = url;
    }
    async loadString(): Promise<string> {
      if (this.url.startsWith("http://127.0.0.1")) {
        if (state.snapshotMode === "fail") throw new Error("offline");
        if (state.snapshotMode === "401") {
          this.response = { statusCode: 401 };
          return JSON.stringify({ error: "token non valido" });
        }
        this.response = { statusCode: 200 };
        return JSON.stringify(state.payload);
      }
      if (this.url.startsWith("https://query1.finance.yahoo.com")) {
        const match = this.url.match(/\/chart\/([^?]+)/);
        const ticker = decodeURIComponent(match ? match[1] : "");
        state.yahooRequests.push(ticker);
        if (state.yahooMode === "fail") throw new Error("offline");
        const price = state.yahooPrices[ticker];
        if (!price) {
          this.response = { statusCode: 404 };
          return "{}";
        }
        this.response = { statusCode: 200 };
        return JSON.stringify({
          chart: {
            result: [
              {
                meta: {
                  regularMarketPrice: price,
                  currency: state.yahooCurrency,
                  regularMarketTime: Math.floor(Date.now() / 1000),
                },
              },
            ],
          },
        });
      }
      throw new Error(`URL inatteso nel test: ${this.url}`);
    }
  }

  const g = globalThis as any;
  g.Color = MockColor;
  g.Font = MockFont;
  g.Size = MockSize;
  g.Rect = MockRect;
  g.LinearGradient = MockGradient;
  g.ListWidget = MockWidget;
  g.DrawContext = MockDrawContext;
  g.Request = MockRequest;
  g.FileManager = {
    local() {
      return {
        documentsDirectory: () => "/docs",
        joinPath: (base: string, name: string) => `${base}/${name}`,
        fileExists: (path: string) => state.files.has(path),
        readString: (path: string) => {
          if (!state.files.has(path)) throw new Error("file mancante");
          return state.files.get(path) as string;
        },
        writeString: (path: string, content: string) => {
          state.files.set(path, content);
        },
      };
    },
  };
  g.Script = {
    setWidget(widget: any) {
      state.widget = widget;
    },
    complete() {
      state.completed = true;
    },
  };
  Object.defineProperty(g, "config", {
    configurable: true,
    get: () => state.config,
  });
}

function newState(payload: any): MockState {
  return {
    payload,
    snapshotMode: "ok",
    yahooMode: "ok",
    yahooPrices: { TST: 120 },
    yahooCurrency: "EUR",
    yahooRequests: [],
    files: new Map(),
    config: { runsInWidget: true, widgetFamily: "medium", widgetParameter: null },
    widget: null,
    dynamicColors: 0,
    completed: false,
  };
}

async function runScript(
  state: MockState,
  script: string,
  family: string,
  parameter: string | null = null,
): Promise<{ texts: string[]; images: number; widget: any }> {
  installMock(state);
  state.config = {
    runsInWidget: true,
    widgetFamily: family,
    widgetParameter: parameter,
  };
  state.widget = null;
  state.dynamicColors = 0;
  state.completed = false;
  const source = readFileSync(join(scriptableDir, script), "utf8")
    .replaceAll("__CIFRA_URL__", "http://127.0.0.1:47811/scriptable/v1/snapshot")
    .replaceAll("__CIFRA_TOKEN__", "token-di-prova");
  const file = join(tempDir, `run-${scriptRun++}.mjs`);
  writeFileSync(file, source, "utf8");
  await import(pathToFileURL(file).href);
  expect(state.completed).toBe(true);
  expect(state.widget).not.toBeNull();
  return {
    texts: collectTexts(state.widget),
    images: collectImages(state.widget),
    widget: state.widget,
  };
}

describe("widget Scriptable con lo snapshot Cifra", () => {
  test("i tre script leggono il JSON reale senza errori", async () => {
    const payload = loadSnapshot();
    expect(payload.liquidity.total_minor).toBeGreaterThan(0);
    expect(Array.isArray(payload.liquidity.accounts)).toBe(true);
    expect(payload.liquidity.accounts[0]).toHaveProperty("transaction_count");
    expect(Array.isArray(payload.liquidity.preferred)).toBe(true);
    expect(payload.portfolio.holdings[0]).toHaveProperty("ticker");
    expect(payload.portfolio.holdings[0]).toHaveProperty("quantity");
    expect(payload.generated_at).toBeTruthy();

    const state = newState(payload);
    const liquidita = await runScript(state, "Liquidita.js", "medium", "auto");
    expect(liquidita.texts.join(" | ")).toContain("12.485,00 €");
    expect(liquidita.texts.join(" | ")).toContain("totale su tutti i conti");
    expect(liquidita.texts).toContain("Conto risparmio");

    const portafoglio = await runScript(state, "Portafoglio.js", "medium", "auto");
    const portfolioText = portafoglio.texts.join(" | ");
    expect(state.yahooRequests).toContain("TST");
    expect(portfolioText).toContain("600,00 €");
    expect(portfolioText).toContain("ETF test · TST");
    expect(portfolioText).toContain("Yahoo");
    expect(portafoglio.images).toBeGreaterThanOrEqual(1);

    const patrimonio = await runScript(state, "Patrimonio.js", "medium", "auto");
    const patrimonioText = patrimonio.texts.join(" | ");
    expect(patrimonioText).toContain("12.985,00 €");
    expect(patrimonioText).toContain("12.485,00 €");
    expect(patrimonioText).toContain("Conto risparmio");
  });

  test("Liquidità mostra preferiti, parametro conti e tutti i temi", async () => {
    const state = newState(loadSnapshot());

    const small = await runScript(state, "Liquidita.js", "small", null);
    const smallText = small.texts.join(" | ");
    expect(smallText).toContain("12.485,00 €");
    expect(smallText).toContain("Conto risparmio");
    expect(smallText).not.toContain("Conto principale");
    expect(state.dynamicColors).toBeGreaterThan(0);

    const picked = await runScript(
      state,
      "Liquidita.js",
      "medium",
      "tema=vetro; conti=Conto principale, Contanti",
    );
    const pickedText = picked.texts.join(" | ");
    expect(pickedText).toContain("Conto principale");
    expect(pickedText).toContain("Contanti");
    expect(pickedText).not.toContain("Conto risparmio");
    expect(pickedText).toContain("12.485,00 €");

    const forced = await runScript(state, "Liquidita.js", "small", "chiaro");
    expect(state.dynamicColors).toBe(0);
    expect(forced.texts.join(" | ")).toContain("12.485,00 €");

    const missing = await runScript(state, "Liquidita.js", "medium", "conti=Non esiste");
    expect(missing.texts.join(" | ")).toContain("Non trovati: Non esiste");

    for (const theme of ["auto", "chiaro", "scuro", "vetro"]) {
      for (const family of ["small", "medium", "large", "extraLarge"]) {
        const result = await runScript(state, "Liquidita.js", family, theme);
        expect(result.texts.join(" | ")).toContain("12.485,00 €");
      }
    }
  });

  test("Portafoglio: Yahoo, poi cache Yahoo, poi valore archivio", async () => {
    const state = newState(loadSnapshot());

    const live = await runScript(state, "Portafoglio.js", "large", "tema=scuro");
    expect(live.texts.join(" | ")).toContain("600,00 €");
    expect(live.texts.join(" | ")).toContain("ETF test · TST");
    expect(live.texts.join(" | ")).toContain("in 6 settimane");
    expect(live.images).toBeGreaterThanOrEqual(1);
    expect(state.files.has("/docs/cifra-yahoo-cache.json")).toBe(true);

    // Yahoo cade: deve usare l'ultima quotazione in cache (120), non 100.
    state.yahooMode = "fail";
    const cached = await runScript(state, "Portafoglio.js", "medium", "auto");
    expect(cached.texts.join(" | ")).toContain("600,00 €");
    expect(cached.texts.join(" | ")).toContain("Cache Yahoo");

    // Senza cache Yahoo resta il valore dell'archivio: 5 × 100 = 500.
    state.files.delete("/docs/cifra-yahoo-cache.json");
    const archive = await runScript(state, "Portafoglio.js", "extraLarge", "tema=vetro");
    expect(archive.texts.join(" | ")).toContain("500,00 €");
    expect(archive.texts.join(" | ")).toContain("Yahoo assente");
    expect(archive.images).toBeGreaterThanOrEqual(1);
  });

  test("Cifra chiusa: fallback all'ultima cache con ora visibile", async () => {
    const state = newState(loadSnapshot());
    await runScript(state, "Liquidita.js", "small", null);
    await runScript(state, "Portafoglio.js", "medium", null);
    await runScript(state, "Patrimonio.js", "medium", null);

    state.snapshotMode = "fail";
    state.yahooMode = "fail";
    const liquidita = await runScript(state, "Liquidita.js", "small", null);
    expect(liquidita.texts.join(" | ")).toContain("12.485,00 €");
    expect(liquidita.texts.join(" | ")).toContain("Salvato");
    expect(liquidita.texts.join(" | ")).toContain("chiusa");

    const portafoglio = await runScript(state, "Portafoglio.js", "medium", null);
    expect(portafoglio.texts.join(" | ")).toContain("600,00 €");
    expect(portafoglio.texts.join(" | ")).toContain("Salvato");
    expect(portafoglio.texts.join(" | ")).toContain("Cache Yahoo");

    const patrimonio = await runScript(state, "Patrimonio.js", "medium", null);
    expect(patrimonio.texts.join(" | ")).toContain("12.985,00 €");
    expect(patrimonio.texts.join(" | ")).toContain("Salvato");
  });

  test("token non valido: nessun dato inventato", async () => {
    const state = newState(loadSnapshot());
    state.snapshotMode = "401";
    const result = await runScript(state, "Liquidita.js", "small", null);
    const text = result.texts.join(" | ");
    expect(text).toContain("Apri Cifra");
    expect(text).toContain("Token non valido");
    expect(text).not.toContain("12.485,00 €");
  });

  test("livello Solo totali: resta compatibile senza nomi", async () => {
    const state = newState(loadSnapshot());
    state.payload.level = "totali";
    state.payload.liquidity.accounts = null;
    state.payload.liquidity.preferred = null;
    state.payload.portfolio.holdings = null;
    state.payload.portfolio.series = null;

    const liquidita = await runScript(state, "Liquidita.js", "small", "scuro");
    expect(liquidita.texts.join(" | ")).toContain("12.485,00 €");
    expect(liquidita.texts.join(" | ")).toContain("Livello: solo totale");
    expect(liquidita.texts.join(" | ")).not.toContain("Conto risparmio");

    const portafoglio = await runScript(state, "Portafoglio.js", "medium", "vetro");
    expect(portafoglio.texts.join(" | ")).toContain("500,00 €");
    expect(portafoglio.texts.join(" | ")).toContain("solo valore totale");

    const patrimonio = await runScript(state, "Patrimonio.js", "medium", null);
    expect(patrimonio.texts.join(" | ")).toContain("12.985,00 €");
    expect(patrimonio.texts.join(" | ")).toContain("solo totale");
  });
});
