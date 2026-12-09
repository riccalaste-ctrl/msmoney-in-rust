import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// La build web serve all'anteprima; l'app desktop usa lo stesso bundle in Tauri.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  server: {
    host: "127.0.0.1",
    port: 5173,
    strictPort: true,
    // La preview web parla con il server Rust locale: stessa logica di Tauri.
    // La matrice visiva e2e punta a un secondo server con archivio proprio.
    proxy: {
      "/api": process.env.CIFRA_API_TARGET ?? "http://127.0.0.1:8787",
    },
  },
  build: {
    target: "es2022",
    sourcemap: false,
  },
});
