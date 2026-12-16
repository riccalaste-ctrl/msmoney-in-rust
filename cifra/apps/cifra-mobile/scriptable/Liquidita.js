// Cifra · Liquidità — widget piccolo 2×2 per Scriptable (iOS)
//
// 1. In Cifra: Altro > Dati per Scriptable, scegli un livello e copia URL e token.
// 2. In Scriptable: nuovo script, incolla questo file, sostituisci le due righe
//    qui sotto con i valori copiati.
// 3. Tieni premuto sulla schermata Home, aggiungi Scriptable, scegli questo
//    script e la dimensione piccola.
//
// Il widget legge solo i numeri che il livello di consenso permette. Se Cifra
// è chiusa, mostra l'ultima risposta salvata con l'ora: nessun numero inventato.

const CIFRA_URL = "__CIFRA_URL__";
const CIFRA_TOKEN = "__CIFRA_TOKEN__";
const CACHE_NAME = "cifra-liquidita-cache.json";

// ---------------------------------------------------------------- aspetto
const BG = Color.dynamic(new Color("#ffffff", 0.92), new Color("#111114", 0.92));
const PRIMARY = Color.dynamic(new Color("#111114"), new Color("#f5f5f7"));
const SECONDARY = Color.dynamic(new Color("#6b6b70"), new Color("#a1a1a6"));
const ACCENT = Color.dynamic(new Color("#0a7f5a"), new Color("#3ddc97"));

function addText(stack, text, size, color, bold) {
  const t = stack.addText(String(text));
  t.font = bold ? Font.boldSystemFont(size) : Font.systemFont(size);
  t.textColor = color;
  t.lineLimit = 1;
  t.minimumScaleFactor = 0.6;
  return t;
}

function moneyFromMinor(minor) {
  const sign = minor < 0 ? "-" : "";
  const abs = Math.abs(minor);
  const units = String(Math.floor(abs / 100)).replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  const cents = String(abs % 100).padStart(2, "0");
  return `${sign}${units},${cents} €`;
}

function shortTime(iso) {
  const date = iso ? new Date(iso) : null;
  if (!date || isNaN(date.getTime())) return "";
  return `${String(date.getHours()).padStart(2, "0")}:${String(date.getMinutes()).padStart(2, "0")}`;
}
function ageMinutes(iso) {
  const date = iso ? new Date(iso) : null;
  if (!date || isNaN(date.getTime())) return null;
  return Math.max(0, Math.floor((Date.now() - date.getTime()) / 60000));
}

function ageText(iso) {
  const minutes = ageMinutes(iso);
  if (minutes === null) return "";
  if (minutes < 1) return "ora";
  if (minutes < 60) return `${minutes} min fa`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours} h fa`;
  return `${Math.floor(hours / 24)} g fa`;
}

function stampText(iso, live) {
  const time = shortTime(iso);
  const age = ageText(iso);
  return `${live ? "Aggiornato" : "Salvato"} ${time}${age ? ` · ${age}` : ""}`;
}

function isStale(iso) {
  const minutes = ageMinutes(iso);
  return minutes !== null && minutes >= 30;
}


function cachePath() {
  const fm = FileManager.local();
  return fm.joinPath(fm.documentsDirectory(), CACHE_NAME);
}

function readCache() {
  try {
    const fm = FileManager.local();
    const path = cachePath();
    if (!fm.fileExists(path)) return null;
    const parsed = JSON.parse(fm.readString(path));
    if (!parsed || !parsed.data) return null;
    return {
      data: parsed.data,
      saved_at: parsed.saved_at || new Date().toISOString(),
      live: false,
      refresh_after: new Date(Date.now() + 5 * 60 * 1000),
    };
  } catch (error) {
    return null;
  }
}

function writeCache(data) {
  try {
    const fm = FileManager.local();
    fm.writeString(cachePath(), JSON.stringify({ saved_at: new Date().toISOString(), data }));
  } catch (error) {
    // La cache è un aiuto, non un requisito.
  }
}

async function fetchData() {
  if (
    !CIFRA_URL ||
    CIFRA_URL.indexOf("__CIFRA") === 0 ||
    !CIFRA_TOKEN ||
    CIFRA_TOKEN.indexOf("__CIFRA") === 0
  ) {
    throw new Error("Configura URL e token nelle prime righe.");
  }
  const bust = `${CIFRA_URL}${CIFRA_URL.indexOf("?") === -1 ? "?" : "&"}ts=${Date.now()}`;
  const request = new Request(bust);
  request.timeoutInterval = 4;
  request.headers = {
    Authorization: `Bearer ${CIFRA_TOKEN}`,
    "Cache-Control": "no-cache",
  };
  const body = await request.loadString();
  const code = request.response ? request.response.statusCode : 0;
  if (code !== 200) {
    let reason = `HTTP ${code}`;
    try {
      const parsed = JSON.parse(body);
      if (parsed.error) reason = parsed.error;
    } catch (error) {
      // Il corpo non è JSON: resta il codice.
    }
    throw new Error(reason);
  }
  const data = JSON.parse(body);
  const fetchedAt = new Date();
  writeCache(data);
  return {
    data,
    saved_at: fetchedAt.toISOString(),
    live: true,
    refresh_after: new Date(fetchedAt.getTime() + 15 * 60 * 1000),
  };
}

function setupHint(widget, text) {
  addText(widget, "Liquidità", 10, SECONDARY, true);
  widget.addSpacer(6);
  addText(widget, "Apri Cifra", 18, PRIMARY, true);
  addText(widget, text, 9, SECONDARY, false);
  widget.addSpacer();
  addText(widget, "Tocca per aprire Cifra.", 8, SECONDARY, false);
}

async function build() {
  const widget = new ListWidget();
  widget.backgroundColor = BG;
  widget.setPadding(13, 14, 12, 14);
  widget.url = "cifra://portfolio";

  let result = null;
  let error = null;
  try {
    result = await fetchData();
  } catch (cause) {
    error = cause;
    result = readCache();
  }

  if (!result) {
    setupHint(widget, error ? String(error.message || error) : "Nessun dato: apri Cifra e attiva il consenso.");
    widget.refreshAfterDate = new Date(Date.now() + 5 * 60 * 1000);
    return widget;
  }

  widget.refreshAfterDate = result.refresh_after;
  const data = result.data;
  addText(widget, "Liquidità", 10, SECONDARY, true);
  widget.addSpacer(3);
  addText(
    widget,
    data.liquidity.total_text || moneyFromMinor(data.liquidity.total_minor || 0),
    24,
    PRIMARY,
    true,
  );
  addText(widget, "su tutti i conti", 9, SECONDARY, false);
  widget.addSpacer(7);

  const accounts = data.liquidity.accounts || [];
  if (accounts.length === 0) {
    addText(widget, data.level === "totali" ? "Livello: solo totale" : "Nessun conto visibile", 9, SECONDARY, false);
  } else {
    for (const account of accounts.slice(0, 3)) {
      const row = widget.addStack();
      row.layoutHorizontally();
      const name = row.addText(account.name);
      name.font = Font.systemFont(10);
      name.textColor = SECONDARY;
      name.lineLimit = 1;
      row.addSpacer();
      const value = row.addText(account.balance_text || moneyFromMinor(account.balance_minor || 0));
      value.font = Font.semiboldMonospacedSystemFont(10);
      value.textColor = PRIMARY;
      value.lineLimit = 1;
      value.minimumScaleFactor = 0.7;
    }
  }

  widget.addSpacer();
  const footer = widget.addStack();
  footer.layoutHorizontally();
  const stampIso = result.live ? data.generated_at : result.saved_at;
  const stale = !result.live || isStale(stampIso);
  const stamp = footer.addText(stampText(stampIso, result.live));
  stamp.font = Font.systemFont(8);
  stamp.textColor = SECONDARY;
  footer.addSpacer();
  if (stale) {
    const offline = footer.addText(result.live ? "Dati vecchi" : "Cifra chiusa");
    offline.font = Font.systemFont(8);
    offline.textColor = ACCENT;
  }

  if (error) {
    const note = widget.addText(String(error.message || error));
    note.font = Font.systemFont(8);
    note.textColor = SECONDARY;
    note.lineLimit = 1;
    note.minimumScaleFactor = 0.7;
  }
  return widget;
}

const widget = await build();
// iOS decide quando eseguire davvero: questo è il minimo richiesto.
if (config.runsInWidget) {
  Script.setWidget(widget);
} else {
  await widget.presentSmall();
}
Script.complete();
