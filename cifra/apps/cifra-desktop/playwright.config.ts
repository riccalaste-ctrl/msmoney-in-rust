import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
  // La matrice visiva apre 176 contesti browser: il limite per test evita che
  // un singolo caso blocchi l'intera suite, mentre quello globale lascia
  // spazio a un run completo su una macchina sola.
  timeout: 180_000,
  globalTimeout: 900_000,
  expect: { timeout: 15_000 },
  // Il benchmark 60 fps gira isolato con `bun run e2e:perf`.
  testIgnore: /ledger\.perf\.spec\.ts/,
  fullyParallel: true,
  reporter: "list",
  use: {
    baseURL: "http://127.0.0.1:61000",
    trace: "retain-on-failure",
  },
  projects: [
    {
      name: "a11y",
      // Le mutazioni del registro usano il dev server condiviso: la matrice
      // visiva parte solo dopo che hanno ripristinato l'archivio.
      testIgnore: [
        /ledger\.keyboard\.spec\.ts/,
        /ledger\.perf\.spec\.ts/,
        /import\.spec\.ts/,
        /shell\.visual\.spec\.ts/,
      ],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      name: "mutations",
      testMatch: /ledger\.keyboard\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // L'import scrive sullo stesso archivio e2e: parte dopo le mutazioni
      // del registro e ripristina lo stato prima della matrice visiva.
      name: "imports",
      testMatch: /import\.spec\.ts/,
      dependencies: ["mutations"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Nome storico del progetto: mantiene il suffisso degli snapshot
      // `-chromium-win32` già committati.
      name: "chromium",
      testMatch: /shell\.visual\.spec\.ts/,
      dependencies: ["mutations", "imports"],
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
      // Il test M1-06 usa il vero motore Rust: niente mutazioni simulate.
      command: "bun scripts/e2e-dev-server.mjs",
      url: "http://127.0.0.1:8787/api/health",
      reuseExistingServer: false,
      timeout: 180_000,
    },
  ],
});
