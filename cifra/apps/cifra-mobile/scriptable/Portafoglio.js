// Cifra · Portafoglio — widget medio, grande o a schermo intero per Scriptable
//
// 1. In Cifra: Altro > Dati per Scriptable, scegli il livello «Completo» e
//    copia URL e token.
// 2. In Scriptable: nuovo script, incolla questo file, sostituisci le due righe
//    qui sotto con i valori copiati.
// 3. Aggiungi il widget e scegli la dimensione. Medio: 2 posizioni. Grande e
//    a schermo intero: 5 posizioni, andamento breve e composizione.
//
// Senza Cifra aperta mostra l'ultima risposta salvata con l'ora.

const CIFRA_URL = "__CIFRA_URL__";
const CIFRA_TOKEN = "__CIFRA_TOKEN__";
const CACHE_NAME = "cifra-portafoglio-cache.json";

const BG = Color.dynamic(new Color("#ffffff", 0.92), new Color("#111114", 0.92));
const PRIMARY = Color.dynamic(new Color("#111114"), new Color("#f5f5f7"));
const SECONDARY = Color.dynamic(new Color("#6b6b70"), new Color("#a1a1a6"));
const POSITIVE = Color.dynamic(new Color("#0a7f5a"), new Color("#3ddc97"));
const NEGATIVE = Color.dynamic(new Color("#b3261e"), new Color("#ff6b6b"));
const TRACK = Color.dynamic(new Color("#000000", 0.10), new Color("#ffffff", 0.14));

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

function familyWidth(family) {
  if (family === "small") return 130;
  if (family === "medium") return 305;
  return 305; // large ed extraLarge: la colonna utile è la stessa
}

function addBar(widget, share, width) {
  const track = widget.addStack();
  track.layoutHorizontally();
  track.size = new Size(width, 3);
  track.backgroundColor = TRACK;
  track.cornerRadius = 2;
  const filled = track.addStack();
  filled.size = new Size(Math.max(2, Math.round(width * share)), 3);
  filled.backgroundColor = POSITIVE;
  filled.cornerRadius = 2;
  track.addSpacer();
}

function setupHint(widget, text) {
  addText(widget, "Portafoglio", 10, SECONDARY, true);
  widget.addSpacer(6);
  addText(widget, "Apri Cifra", 18, PRIMARY, true);
  addText(widget, text, 9, SECONDARY, false);
  widget.addSpacer();
  addText(widget, "Il livello «Completo» mostra le posizioni.", 8, SECONDARY, false);
}

function trendText(series) {
  if (!Array.isArray(series) || series.length < 2) return "";
  const first = series[0].value_minor || 0;
  const last = series[series.length - 1].value_minor || 0;
  const delta = last - first;
  const sign = delta > 0 ? "+" : "";
  return `${sign}${moneyFromMinor(delta)} in ${series.length} settimane`;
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
    setupHint(widget, error ? String(error.message || error) : "Nessun dato: apri Cifra e attiva il consenso.");
    widget.refreshAfterDate = new Date(Date.now() + 5 * 60 * 1000);
    return widget;
  }

  widget.refreshAfterDate = result.refresh_after;
  const data = result.data;
  const portfolio = data.portfolio;
  const width = familyWidth(family);
  const limit = family === "small" ? 1 : family === "medium" ? 2 : 5;

  addText(widget, "Portafoglio", 10, SECONDARY, true);
  widget.addSpacer(2);
  addText(widget, portfolio.value_text || moneyFromMinor(portfolio.value_minor || 0), family === "small" ? 20 : 26, PRIMARY, true);

  const gainRow = widget.addStack();
  gainRow.layoutHorizontally();
  const gain = gainRow.addText(`${portfolio.gain_text}  ${portfolio.gain_pct}`);
  gain.font = Font.semiboldMonospacedSystemFont(10);
  gain.textColor = (portfolio.gain_minor || 0) >= 0 ? POSITIVE : NEGATIVE;
  gain.lineLimit = 1;
  gain.minimumScaleFactor = 0.7;

  const trend = trendText(portfolio.series);
  if (trend) {
    gainRow.addSpacer();
    const trendLabel = gainRow.addText(trend);
    trendLabel.font = Font.systemFont(9);
    trendLabel.textColor = SECONDARY;
    trendLabel.lineLimit = 1;
  }

  widget.addSpacer(6);

  const holdings = portfolio.holdings || [];
  if (holdings.length === 0) {
    addText(
      widget,
      data.level === "completo" ? "Nessuna posizione nell'archivio." : "Livello attuale: solo valore totale.",
      9,
      SECONDARY,
      false,
    );
  } else {
    for (const holding of holdings.slice(0, limit)) {
      const row = widget.addStack();
      row.layoutHorizontally();
      const name = row.addText(holding.name);
      name.font = Font.systemFont(10);
      name.textColor = PRIMARY;
      name.lineLimit = 1;
      row.addSpacer();
      const value = row.addText(holding.value_text || "");
      value.font = Font.semiboldMonospacedSystemFont(10);
      value.textColor = SECONDARY;
      value.lineLimit = 1;
      row.addSpacer();
      const share = Math.max(0, Math.min(1, parseFloat(holding.weight) || 0));
      const pct = row.addText(`${Math.round(share * 100)}%`);
      pct.font = Font.systemFont(9);
      pct.textColor = SECONDARY;
      addBar(widget, share, width);
      widget.addSpacer(4);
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
    offline.textColor = POSITIVE;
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

const family = config.widgetFamily || "medium";
const widget = await build(family);
// Portafoglio: una richiesta all'ora. iOS può rimandare per risparmiare batteria.
if (config.runsInWidget) {
  Script.setWidget(widget);
} else if (family === "large") {
  await widget.presentLarge();
} else {
  await widget.presentMedium();
}
Script.complete();
