import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
  testMatch: "editorial.visual.spec.ts",
  timeout: 300_000,
  reporter: "list",
  use: { baseURL: "http://127.0.0.1:61010" },
  webServer: { command: "bun x ladle serve --host 127.0.0.1 --port 61010", url: "http://127.0.0.1:61010", reuseExistingServer: true, timeout: 120_000 },
});
