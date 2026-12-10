/**
 * Prova end-to-end sull'APK Android già avviato: parla con la WebView tramite
 * Chrome DevTools Protocol e chiama gli stessi comandi Tauri usati dalla
 * schermata "Scambio dati". Crea l'archivio di prova, aggiunge tre movimenti,
 * esporta il file `.cifra`, lo reimporta e confronta i conteggi. Poi ricarica
 * l'app e la sblocca, così lo screenshot mostra i dati.
 *
 * Uso (dentro il workflow): bun run scripts/android-roundtrip.mjs
 */

const DEVTOOLS = "http://127.0.0.1:9222/json";
const PASSWORD = "password-ci-cifra";

async function waitForTarget() {
  for (let attempt = 0; attempt < 30; attempt += 1) {
    try {
      const targets = await (await fetch(DEVTOOLS)).json();
      const page = targets.find((target) => target.type === "page");
      if (page?.webSocketDebuggerUrl) return page;
    } catch {
      // La WebView non è ancora pronta: si riprova.
    }
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  throw new Error("WebView non raggiungibile su http://127.0.0.1:9222/json");
}

const target = await waitForTarget();
console.log(`CDP: ${target.url}`);

const socket = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
  socket.onopen = resolve;
  socket.onerror = () => reject(new Error("connessione CDP non riuscita"));
});

let nextId = 1;
const pending = new Map();
socket.onmessage = (event) => {
  const message = JSON.parse(event.data);
  if (message.id && pending.has(message.id)) {
    const { resolve, reject } = pending.get(message.id);
    pending.delete(message.id);
    if (message.error) reject(new Error(message.error.message));
    else resolve(message.result);
  }
};

function cdp(method, params = {}) {
  const id = nextId;
  nextId += 1;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    socket.send(JSON.stringify({ id, method, params }));
  });
}

async function evaluate(expression) {
  const result = await cdp("Runtime.evaluate", {
    expression,
    awaitPromise: true,
    returnByValue: true,
    timeout: 120000,
  });
  if (result.exceptionDetails) {
    const detail = result.exceptionDetails.exception?.description ?? result.exceptionDetails.text;
    throw new Error(`errore nella WebView: ${detail}`);
  }
  return result.result?.value;
}

const roundTrip = await evaluate(`(async () => {
  const invoke = window.__TAURI_INTERNALS__.invoke;
  const folder = await invoke("default_data_dir");
  let bundle = null;
  try {
    await invoke("first_run_start", { request: { folder, password: "${PASSWORD}" } });
  } catch (error) {
    // Archivio già creato in un avvio precedente: si procede con lo sblocco.
  }
  try {
    bundle = await invoke("first_run_finish", {
      request: { base_currency: "EUR", account_name: "Conto CI", account_kind: "asset" },
    });
  } catch (error) {
    bundle = await invoke("unlock", { password: "${PASSWORD}" });
  }
  const account = bundle.accounts.find((item) => item.kind === "asset") ?? bundle.accounts[0];
  const category = bundle.categories.find((item) => item.kind === "expense") ?? bundle.categories[0];
  if (!account) throw new Error("nessun conto creato dal primo avvio");
  if (!category) throw new Error("nessuna categoria disponibile");
  const moves = [
    { day: "2026-12-01", amount: 125000, memo: "Stipendio di prova" },
    { day: "2026-12-02", amount: -3499, memo: "Spesa di prova" },
    { day: "2026-12-03", amount: -720, memo: "Caffè di prova" },
  ];
  for (const move of moves) {
    bundle = await invoke("add_transaction", {
      input: {
        date: move.day,
        amount_minor: move.amount,
        account_id: account.id,
        category_id: category.id,
        memo: move.memo,
        payee: "CI",
        splits: [],
      },
    });
  }
  const before = { accounts: bundle.state.accounts, entries: bundle.state.entries };
  const exported = await invoke("exchange_export");
  const header = atob(exported.content_base64.slice(0, 32));
  const imported = await invoke("exchange_import", {
    request: { file_name: "prova-ci.cifra", content_base64: exported.content_base64 },
  });
  const after = {
    accounts: imported.bundle.state.accounts,
    entries: imported.bundle.state.entries,
  };
  window.__CIFRA_CI = { folder, before, after, exported };
  return {
    folder,
    before,
    after,
    fileName: exported.file_name,
    size: exported.size,
    schemaVersion: exported.schema_version,
    sha256: exported.sha256,
    sqliteHeader: header.startsWith("SQLite format 3"),
  };
})()`);

console.log("ROUNDTRIP:", JSON.stringify(roundTrip));

if (!roundTrip.sqliteHeader) throw new Error("il file esportato non è un database SQLite");
if (roundTrip.size < 1024) throw new Error(`file esportato troppo piccolo: ${roundTrip.size} byte`);
if (roundTrip.before.accounts !== roundTrip.after.accounts) {
  throw new Error(`conti diversi dopo l'import: ${roundTrip.before.accounts} -> ${roundTrip.after.accounts}`);
}
if (roundTrip.before.entries !== roundTrip.after.entries) {
  throw new Error(`scritture diverse dopo l'import: ${roundTrip.before.entries} -> ${roundTrip.after.entries}`);
}
if (roundTrip.after.entries < 3) {
  throw new Error(`scritture attese almeno 3, trovate ${roundTrip.after.entries}`);
}

// Ricarica e sblocca con la UI: lo screenshot deve mostrare i dati, non il login.
await cdp("Page.enable").catch(() => undefined);
await cdp("Page.reload", { ignoreCache: true }).catch(() => undefined);
await new Promise((resolve) => setTimeout(resolve, 4000));
const screen = await evaluate(`(async () => {
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  for (let attempt = 0; attempt < 20; attempt += 1) {
    if (document.querySelector('input[type="password"]')) break;
    await sleep(500);
  }
  const input = document.querySelector('input[type="password"]');
  if (!input) return { unlocked: false, text: document.body.innerText.slice(0, 300) };
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
  setter.call(input, "${PASSWORD}");
  input.dispatchEvent(new Event("input", { bubbles: true }));
  await sleep(150);
  const button = Array.from(document.querySelectorAll("button")).find((item) =>
    /Sblocca/.test(item.textContent ?? ""),
  );
  if (!button) return { unlocked: false, text: document.body.innerText.slice(0, 300) };
  button.click();
  await sleep(4000);
  return { unlocked: true, text: document.body.innerText.slice(0, 300) };
})()`);

console.log("SCHERMO:", JSON.stringify(screen));
if (!screen.unlocked) throw new Error("sblocco dalla UI non riuscito");
console.log("OK: round-trip .cifra verificato sull'emulatore");
socket.close();
