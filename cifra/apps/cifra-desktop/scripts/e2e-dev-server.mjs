/**
 * Avvia il server Rust della preview su un archivio e2e isolato.
 * Playwright lancia i comandi tramite cmd.exe su Windows: uno script Node
 * evita di dipendere dalla sintassi `VAR=valore comando` di POSIX.
 */
import { rmSync } from "node:fs";
import { spawn } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../../..");
// Ogni istanza ha archivio e porta propri: la matrice visiva non condivide lo
// stato con i test che scrivono sull'archivio principale.
const dir = process.env.CIFRA_DEV_DIR ?? "target/cifra-e2e";
rmSync(resolve(root, dir), { recursive: true, force: true });

const child = spawn("cargo", ["run", "-q", "-p", "cifra-api", "--bin", "dev_server"], {
  cwd: root,
  env: {
    ...process.env,
    CIFRA_DEV_DIR: dir,
    // I giorni di ritardo delle fatture dipendono dal giorno del server:
    // fissarlo rende riproducibili i riferimenti visivi.
    CIFRA_DEV_TODAY: "2026-12-03",
  },
  stdio: "inherit",
});

const stop = () => child.kill();
process.on("SIGTERM", stop);
process.on("SIGINT", stop);
child.on("exit", (code) => process.exit(code ?? 0));
