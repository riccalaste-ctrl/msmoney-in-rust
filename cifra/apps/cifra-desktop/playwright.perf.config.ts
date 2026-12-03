import { defineConfig, devices } from "@playwright/test";

// Benchmark isolato: nessun altro test in esecuzione, così la misura dei
// frame non viene falsata dal carico degli altri browser Playwright.
export default defineConfig({
  testDir: "./e2e",
  testMatch: "ledger.perf.spec.ts",
  fullyParallel: false,
  workers: 1,
  reporter: "list",
  use: {
    baseURL: "http://127.0.0.1:61000",
    trace: "retain-on-failure",
  },
  projects: [
    {
      name: "performance",
      use: { ...devices["Desktop Chrome"] },
    },
  ],
  webServer: [
    {
      command: "bun x ladle serve --port 61000",
      url: "http://127.0.0.1:61000",
      reuseExistingServer: true,
      timeout: 120_000,
    },
    {
      command: "bun scripts/e2e-dev-server.mjs",
      url: "http://127.0.0.1:8787/api/health",
      reuseExistingServer: false,
      timeout: 180_000,
    },
  ],
});
