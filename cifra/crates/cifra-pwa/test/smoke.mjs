// Prova di andata e ritorno del motore WASM, senza browser.
// Usa il ripiego in memoria di storage_host.js: crea, salva, riapre.
import { account_count, close, create_vault, open_vault, save, version } from "../pkg/cifra_pwa.js";

create_vault("/vault.cifra", "prova");
save();
close();

open_vault("/vault.cifra", "prova");
const accounts = account_count();
close();

if (accounts !== 0) {
  console.error(`FAIL: conti attesi 0, trovati ${accounts}`);
  process.exit(1);
}
console.log(`SMOKE: schema ${version()}, conti ${accounts}`);
