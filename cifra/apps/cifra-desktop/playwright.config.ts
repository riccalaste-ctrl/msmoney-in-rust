import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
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
      name: "chromium",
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
