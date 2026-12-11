import { defineConfig } from "vite";

// Il frontend parla solo con i comandi Tauri (IPC): nessuna rete, nessun proxy.
export default defineConfig({
  clearScreen: false,
  server: {
    host: "127.0.0.1",
    port: 5180,
    strictPort: true,
  },
  build: {
    target: "es2022",
  },
});
