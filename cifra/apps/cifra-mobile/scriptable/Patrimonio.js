// Cifra · Patrimonio — widget piccolo o medio per Scriptable
//
// Somma la liquidità di tutti i conti e il valore del portafoglio. Funziona
// anche con il livello «Solo totali»: in quel caso non mostra nomi di conti.
//
// 1. In Cifra: Altro > Dati per Scriptable, copia URL e token.
// 2. In Scriptable: nuovo script, incolla questo file e sostituisci le due
//    righe qui sotto.
// 3. Aggiungi il widget, dimensione piccola o media.

const CIFRA_URL = "__CIFRA_URL__";
const CIFRA_TOKEN = "__CIFRA_TOKEN__";
const CACHE_NAME = "cifra-patrimonio-cache.json";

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

async function build(family) {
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
    addText(widget, "Patrimonio", 10, SECONDARY, true);
    widget.addSpacer(6);
    addText(widget, "Apri Cifra", 18, PRIMARY, true);
    addText(widget, error ? String(error.message || error) : "Attiva il consenso in Altro.", 9, SECONDARY, false);
    widget.addSpacer();
    addText(widget, "Tocca per aprire Cifra.", 8, SECONDARY, false);
    widget.refreshAfterDate = new Date(Date.now() + 5 * 60 * 1000);
    return widget;
  }

  widget.refreshAfterDate = result.refresh_after;
  const data = result.data;
  const liquidity = data.liquidity.total_minor || 0;
  const portfolio = data.portfolio.value_minor || 0;
  const total = liquidity + portfolio;

  addText(widget, "Patrimonio", 10, SECONDARY, true);
  widget.addSpacer(3);
  addText(widget, moneyFromMinor(total), family === "small" ? 22 : 28, PRIMARY, true);
  addText(widget, "liquidità + portafoglio", 9, SECONDARY, false);
  widget.addSpacer(9);

  const rows = [
    ["Liquidità", data.liquidity.total_text || moneyFromMinor(liquidity)],
    ["Portafoglio", data.portfolio.value_text || moneyFromMinor(portfolio)],
  ];
  for (const [name, value] of rows) {
    const row = widget.addStack();
    row.layoutHorizontally();
    const left = row.addText(name);
    left.font = Font.systemFont(10);
    left.textColor = SECONDARY;
    row.addSpacer();
    const right = row.addText(value);
    right.font = Font.semiboldMonospacedSystemFont(10);
    right.textColor = PRIMARY;
    right.lineLimit = 1;
    right.minimumScaleFactor = 0.7;
  }

  if ((data.portfolio.gain_minor || 0) !== 0) {
    widget.addSpacer(3);
    const gain = widget.addText(`${data.portfolio.gain_text}  ${data.portfolio.gain_pct}`);
    gain.font = Font.systemFont(9);
    gain.textColor = ACCENT;
    gain.lineLimit = 1;
  }

  const accounts = data.liquidity.accounts || [];
  if (family !== "small" && accounts.length > 0) {
    widget.addSpacer(6);
    for (const account of accounts.slice(0, 2)) {
      const row = widget.addStack();
      row.layoutHorizontally();
      const name = row.addText(account.name);
      name.font = Font.systemFont(9);
      name.textColor = SECONDARY;
      name.lineLimit = 1;
      row.addSpacer();
      const value = row.addText(account.balance_text || "");
      value.font = Font.systemFont(9);
      value.textColor = PRIMARY;
    }
  }

  widget.addSpacer();
  const stampIso = result.live ? data.generated_at : result.saved_at;
  const stale = !result.live || isStale(stampIso);
  const footer = widget.addText(`${stampText(stampIso, result.live)}${stale ? " · DATI VECCHI" : ""}`);
  footer.font = Font.systemFont(8);
  footer.textColor = stale ? ACCENT : SECONDARY;
  footer.lineLimit = 1;
  return widget;
}

const family = config.widgetFamily || "small";
const widget = await build(family);
// Una richiesta all'ora; iOS può rimandare per risparmiare batteria.
if (config.runsInWidget) {
  Script.setWidget(widget);
} else if (family === "medium") {
  await widget.presentMedium();
} else {
  await widget.presentSmall();
}
Script.complete();
