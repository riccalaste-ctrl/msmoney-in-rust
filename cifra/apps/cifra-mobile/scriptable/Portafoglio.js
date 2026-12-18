// Cifra · Portafoglio — widget 2×4, grande e a schermo intero per Scriptable
//
// 1. In Cifra: Altro > Dati per Scriptable, scegli il livello «Completo» e
//    copia URL e token (i pulsanti «Copia» li inseriscono già).
// 2. In Scriptable: nuovo script, incolla questo file, sostituisci le due righe
//    qui sotto con i valori copiati.
// 3. Parametro del widget (facoltativo): tema=auto | chiaro | scuro | vetro.
//    auto segue chiaro/scuro di iOS; vetro usa sfondi traslucidi.
// 4. Aggiungi il widget: 2×4 (medio), grande o a schermo intero (extraLarge).
//
// Valore, guadagno, composizione e andamento arrivano dall'archivio Cifra.
// I prezzi correnti arrivano da Yahoo Finance (esce solo il ticker, mai quantità
// o saldi). Se Yahoo non risponde usa l'ultima quotazione salvata in cache,
// poi il valore dell'archivio. Se Cifra è chiusa mostra l'ultima cache con l'ora.

const CIFRA_URL = "__CIFRA_URL__";
const CIFRA_TOKEN = "__CIFRA_TOKEN__";
const CACHE_NAME = "cifra-portafoglio-cache.json";
const YAHOO_CACHE_NAME = "cifra-yahoo-cache.json";
const THEMES = ["auto", "chiaro", "scuro", "vetro"];
const YAHOO_BASE = "https://query1.finance.yahoo.com/v8/finance/chart/";

// ---------------------------------------------------------------- parametri
function parseOptions(raw) {
  const options = { theme: "auto" };
  if (!raw) return options;
  const parts = String(raw).split(/[;\n]/);
  for (let i = 0; i < parts.length; i++) {
    const part = parts[i].trim();
    if (!part) continue;
    const lower = part.toLowerCase();
    if (THEMES.indexOf(lower) !== -1) {
      options.theme = lower;
      continue;
    }
    const eq = part.indexOf("=");
    if (eq <= 0) continue;
    const key = part.slice(0, eq).trim().toLowerCase();
    const value = part.slice(eq + 1).trim().toLowerCase();
    if ((key === "tema" || key === "theme") && THEMES.indexOf(value) !== -1) options.theme = value;
  }
  return options;
}

// ---------------------------------------------------------------- aspetto
function makePalette(theme) {
  const glass = theme === "vetro";
  function pick(lightHex, darkHex, lightAlpha, darkAlpha) {
    const la = lightAlpha === undefined ? 1 : lightAlpha;
    const da = darkAlpha === undefined ? 1 : darkAlpha;
    const light = new Color(lightHex, la);
    const dark = new Color(darkHex, da);
    if (theme === "chiaro") return light;
    if (theme === "scuro") return dark;
    return Color.dynamic(light, dark);
  }
  return {
    glass: glass,
    bgTop: pick("#ffffff", "#2a2a2e", glass ? 0.64 : 0.98, glass ? 0.62 : 0.98),
    bgBottom: pick("#eef1f6", "#111114", glass ? 0.44 : 0.98, glass ? 0.44 : 0.98),
    primary: pick("#111114", "#f5f5f7"),
    secondary: pick("#66666c", "#a1a1a6"),
    positive: pick("#0a7f5a", "#3ddc97"),
    negative: pick("#b3261e", "#ff6b6b"),
    accent: pick("#0a7f5a", "#3ddc97"),
    track: pick("#000000", "#ffffff", 0.1, 0.16),
    bars: [
      pick("#0a7f5a", "#3ddc97"),
      pick("#1f6feb", "#64a8ff"),
      pick("#9a5b13", "#ffb454"),
      pick("#7a3fb8", "#c792ff"),
      pick("#b3261e", "#ff6b6b"),
      pick("#0e7490", "#4dd4e8"),
    ],
  };
}

function applyBackground(widget, palette) {
  widget.backgroundColor = palette.bgBottom;
  const gradient = new LinearGradient();
  gradient.colors = [palette.bgTop, palette.bgBottom];
  gradient.locations = [0, 1];
  widget.backgroundGradient = gradient;
}

function addText(stack, text, size, color, bold) {
  const item = stack.addText(String(text));
  item.font = bold ? Font.boldSystemFont(size) : Font.systemFont(size);
  item.textColor = color;
  item.lineLimit = 1;
  item.minimumScaleFactor = 0.6;
  return item;
}

function formatMinor(minor, currency) {
  const value = Number(minor) || 0;
  const sign = value < 0 ? "-" : "";
  const abs = Math.abs(Math.round(value));
  const units = String(Math.floor(abs / 100)).replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  const cents = String(abs % 100).padStart(2, "0");
  const code = String(currency || "EUR").toUpperCase();
  if (code === "USD") return `${sign}$${units},${cents}`;
  if (code === "GBP") return `${sign}£${units},${cents}`;
  if (code === "CHF") return `${sign}${units},${cents} CHF`;
  if (code === "EUR") return `${sign}${units},${cents} €`;
  return `${sign}${units},${cents} ${code}`;
}

function signedMoney(minor, currency) {
  const value = Number(minor) || 0;
  const text = formatMinor(value, currency);
  return value > 0 ? `+${text}` : text;
}

function signedPct(pct) {
  const value = Number(pct) || 0;
  const sign = value > 0 ? "+" : "";
  return `${sign}${value.toFixed(1).replace(".", ",")}%`;
}

function pad2(value) {
  return String(value).padStart(2, "0");
}

function timeText(iso) {
  const date = iso ? new Date(iso) : null;
  if (!date || isNaN(date.getTime())) return "";
  return `${pad2(date.getHours())}:${pad2(date.getMinutes())}`;
}

// ---------------------------------------------------------------- cache e rete
function localPath(name) {
  const fm = FileManager.local();
  return fm.joinPath(fm.documentsDirectory(), name);
}

function readCache() {
  try {
    const fm = FileManager.local();
    const path = localPath(CACHE_NAME);
    if (!fm.fileExists(path)) return null;
    const parsed = JSON.parse(fm.readString(path));
    if (!parsed || !parsed.data) return null;
    const saved = parsed.saved_at || new Date().toISOString();
    return { data: parsed.data, saved_at: saved, live: false };
  } catch (error) {
    return null;
  }
}

function writeCache(data) {
  try {
    const fm = FileManager.local();
    fm.writeString(localPath(CACHE_NAME), JSON.stringify({ saved_at: new Date().toISOString(), data: data }));
  } catch (error) {
    // La cache è un aiuto, non un requisito.
  }
}

function readYahooCache() {
  try {
    const fm = FileManager.local();
    const path = localPath(YAHOO_CACHE_NAME);
    if (!fm.fileExists(path)) return {};
    const parsed = JSON.parse(fm.readString(path));
    return parsed && typeof parsed === "object" ? parsed : {};
  } catch (error) {
    return {};
  }
}

function writeYahooCache(cache) {
  try {
    const fm = FileManager.local();
    fm.writeString(localPath(YAHOO_CACHE_NAME), JSON.stringify(cache));
  } catch (error) {
    // Senza cache si usa il valore dell'archivio.
  }
}

function hasConfig() {
  return Boolean(
    CIFRA_URL &&
      CIFRA_URL.indexOf("__CIFRA") !== 0 &&
      CIFRA_TOKEN &&
      CIFRA_TOKEN.indexOf("__CIFRA") !== 0,
  );
}

async function fetchSnapshot() {
  if (!hasConfig()) throw new Error("Configura URL e token nelle prime righe.");
  const bust = `${CIFRA_URL}${CIFRA_URL.indexOf("?") === -1 ? "?" : "&"}ts=${Date.now()}`;
  const request = new Request(bust);
  request.timeoutInterval = 4;
  request.headers = {
    Authorization: `Bearer ${CIFRA_TOKEN}`,
    "Cache-Control": "no-cache",
  };
  let body = "";
  try {
    body = await request.loadString();
  } catch (error) {
    throw new Error("Cifra non raggiungibile: apri l'app.");
  }
  const code = request.response ? request.response.statusCode : 0;
  if (code !== 200) {
    let reason = `HTTP ${code}`;
    try {
      const parsed = JSON.parse(body);
      if (parsed && parsed.error) reason = parsed.error;
    } catch (error) {
      // Il corpo non è JSON: resta il codice.
    }
    if (code === 401) reason = "Token non valido: copia di nuovo lo script.";
    throw new Error(reason);
  }
  let data = null;
  try {
    data = JSON.parse(body);
  } catch (error) {
    throw new Error("Risposta non valida dal server locale.");
  }
  writeCache(data);
  return { data: data, saved_at: new Date().toISOString(), live: true };
}

async function yahooQuote(ticker) {
  const url = `${YAHOO_BASE}${encodeURIComponent(ticker)}?range=1d&interval=5m&includePrePost=false`;
  const request = new Request(url);
  request.timeoutInterval = 4;
  request.headers = {
    "User-Agent": "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15",
  };
  let body = "";
  try {
    body = await request.loadString();
  } catch (error) {
    throw new Error("Yahoo non raggiungibile");
  }
  const code = request.response ? request.response.statusCode : 0;
  if (code !== 200) throw new Error(`Yahoo HTTP ${code}`);
  let parsed = null;
  try {
    parsed = JSON.parse(body);
  } catch (error) {
    throw new Error("Risposta Yahoo non valida");
  }
  const result = parsed && parsed.chart && parsed.chart.result && parsed.chart.result[0];
  const meta = result && result.meta;
  const price = meta ? Number(meta.regularMarketPrice) : NaN;
  if (!meta || !isFinite(price) || price <= 0) throw new Error("Prezzo Yahoo assente");
  return {
    price: price,
    currency: String(meta.currency || "").toUpperCase(),
    at: meta.regularMarketTime ? Number(meta.regularMarketTime) * 1000 : Date.now(),
  };
}

/// Applica i prezzi Yahoo alle posizioni; il totale parte da quello
/// dell'archivio e somma solo la differenza delle posizioni aggiornate, così
/// le posizioni oltre il limite o in altra valuta restano contate bene.
async function enrichPortfolio(portfolio, baseCurrency) {
  const holdings = Array.isArray(portfolio.holdings) ? portfolio.holdings : [];
  const cache = readYahooCache();
  let cacheChanged = false;
  const items = new Array(holdings.length);

  const tasks = holdings.map(function (holding, index) {
    return (async function () {
      const ticker = String(holding.ticker || "").trim().toUpperCase();
      const original = Number(holding.value_minor) || 0;
      const item = {
        name: holding.name || "—",
        ticker: ticker,
        quantity: holding.quantity || "",
        value_minor: original,
        base_weight: parseFloat(String(holding.weight || "0").replace(",", ".")) || 0,
        source: "app",
        price: null,
        stamp: null,
      };
      if (!ticker) {
        items[index] = item;
        return;
      }
      let quote = null;
      let fromCache = false;
      try {
        quote = await yahooQuote(ticker);
        cache[ticker] = {
          price: quote.price,
          currency: quote.currency,
          fetched_at: new Date().toISOString(),
        };
        cacheChanged = true;
        item.source = "yahoo";
        item.price = quote.price;
        item.stamp = new Date().toISOString();
      } catch (error) {
        const cached = cache[ticker];
        if (cached && isFinite(Number(cached.price)) && Number(cached.price) > 0) {
          quote = { price: Number(cached.price), currency: String(cached.currency || "").toUpperCase() };
          fromCache = true;
          item.source = "cache";
          item.price = quote.price;
          item.stamp = cached.fetched_at || null;
        } else {
          item.source = "error";
        }
      }
      if (quote) {
        const qty = parseFloat(String(holding.quantity == null ? "" : holding.quantity).replace(",", "."));
        const quoteCurrency = String(quote.currency || holding.currency || baseCurrency || "EUR").toUpperCase();
        const target = String(baseCurrency || "EUR").toUpperCase();
        if (isFinite(qty) && qty > 0 && quoteCurrency === target) {
          item.value_minor = Math.round(qty * quote.price * 100);
          if (fromCache) item.source = "cache";
        } else {
          // Valuta diversa o quantità assente: resta il valore dell'archivio.
          item.source = "app";
          item.price = null;
          item.stamp = null;
        }
      }
      items[index] = item;
    })();
  });
  await Promise.all(tasks);
  if (cacheChanged) writeYahooCache(cache);

  const originalValue = Number(portfolio.value_minor) || 0;
  const originalGain = Number(portfolio.gain_minor) || 0;
  let value = originalValue;
  let gain = originalGain;
  let liveCount = 0;
  let cacheCount = 0;
  let failedCount = 0;
  let yahooStamp = null;
  let cacheStamp = null;
  for (let i = 0; i < items.length; i++) {
    const item = items[i];
    const original = Number(holdings[i].value_minor) || 0;
    if (item.source === "yahoo") {
      value += item.value_minor - original;
      gain += item.value_minor - original;
      liveCount++;
      if (!yahooStamp || String(item.stamp) > yahooStamp) yahooStamp = item.stamp;
    } else if (item.source === "cache") {
      value += item.value_minor - original;
      gain += item.value_minor - original;
      cacheCount++;
      if (item.stamp && (!cacheStamp || String(item.stamp) > cacheStamp)) cacheStamp = item.stamp;
    } else if (item.source === "error") {
      failedCount++;
    }
  }
  const cost = originalValue - originalGain;
  const gainPct = cost > 0 ? (gain / cost) * 100 : 0;
  for (let i = 0; i < items.length; i++) {
    items[i].weight = value > 0 ? items[i].value_minor / value : items[i].base_weight;
  }
  return {
    value_minor: value,
    gain_minor: gain,
    gain_pct: gainPct,
    holdings: items,
    liveCount: liveCount,
    cacheCount: cacheCount,
    failedCount: failedCount,
    yahooStamp: yahooStamp,
    cacheStamp: cacheStamp,
  };
}

// ---------------------------------------------------------------- disegno
function contentWidth(family) {
  if (family === "small") return 122;
  if (family === "extraLarge") return 338;
  return 294;
}

function addSparkline(widget, series, width, height, color) {
  const points = [];
  const list = Array.isArray(series) ? series : [];
  for (let i = 0; i < list.length; i++) {
    const value = Number(list[i] && list[i].value_minor);
    if (isFinite(value)) points.push(value);
  }
  if (points.length < 2) return false;
  let min = points[0];
  let max = points[0];
  for (let i = 1; i < points.length; i++) {
    if (points[i] < min) min = points[i];
    if (points[i] > max) max = points[i];
  }
  const span = max - min || 1;
  const ctx = new DrawContext();
  ctx.size = new Size(width, height);
  ctx.opaque = false;
  ctx.respectScreenScale = true;
  const padX = 2;
  const padY = 3;
  const usableW = Math.max(1, width - padX * 2);
  const usableH = Math.max(1, height - padY * 2);
  const xAt = function (index) {
    return padX + (usableW * index) / (points.length - 1);
  };
  const yAt = function (value) {
    return padY + usableH - ((value - min) / span) * usableH;
  };
  ctx.setStrokeColor(color);
  ctx.setLineWidth(2);
  ctx.moveToPoint(xAt(0), yAt(points[0]));
  for (let i = 1; i < points.length; i++) {
    ctx.addLineToPoint(xAt(i), yAt(points[i]));
  }
  ctx.strokePath();
  ctx.setFillColor(color);
  ctx.fillRect(new Rect(xAt(points.length - 1) - 2, yAt(points[points.length - 1]) - 2, 4, 4));
  const image = widget.addImage(ctx.getImage());
  image.imageSize = new Size(width, height);
  return true;
}

function trendInfo(series) {
  const points = [];
  const list = Array.isArray(series) ? series : [];
  for (let i = 0; i < list.length; i++) {
    const value = Number(list[i] && list[i].value_minor);
    if (isFinite(value)) points.push(value);
  }
  if (points.length < 2) return null;
  const first = points[0];
  const last = points[points.length - 1];
  const delta = last - first;
  return {
    delta: delta,
    pct: first !== 0 ? (delta / Math.abs(first)) * 100 : 0,
    points: points.length,
  };
}

function addHoldingRow(widget, holding, palette, index, width, compact) {
  const color = palette.bars[index % palette.bars.length];
  const row = widget.addStack();
  row.layoutHorizontally();
  const dot = row.addStack();
  dot.size = new Size(6, compact ? 6 : 7);
  dot.cornerRadius = 3;
  dot.backgroundColor = color;
  row.addSpacer(5);
  const label = holding.ticker ? `${holding.name} · ${holding.ticker}` : holding.name;
  const name = addText(row, label, compact ? 9 : 10, palette.primary, false);
  name.lineLimit = 1;
  name.minimumScaleFactor = 0.6;
  row.addSpacer(4);
  const value = row.addText(formatMinor(holding.value_minor, holding.baseCurrency));
  value.font = Font.semiboldMonospacedSystemFont(compact ? 9 : 10);
  value.textColor = palette.primary;
  value.lineLimit = 1;
  value.minimumScaleFactor = 0.65;
  row.addSpacer(4);
  const share = Math.max(0, Math.min(1, Number(holding.weight) || 0));
  const pct = row.addText(`${Math.round(share * 100)}%`);
  pct.font = Font.systemFont(compact ? 8 : 9);
  pct.textColor = palette.secondary;
  pct.lineLimit = 1;

  const track = widget.addStack();
  track.layoutHorizontally();
  track.size = new Size(width, 3);
  track.backgroundColor = palette.track;
  track.cornerRadius = 2;
  const filled = track.addStack();
  filled.size = new Size(Math.max(2, Math.round(width * share)), 3);
  filled.backgroundColor = color;
  filled.cornerRadius = 2;
  track.addSpacer();
}

function setupHint(widget, palette, title, detail) {
  addText(widget, title, 10, palette.secondary, true);
  widget.addSpacer(6);
  addText(widget, "Apri Cifra", 18, palette.primary, true);
  addText(widget, detail, 9, palette.secondary, false);
  widget.addSpacer();
  addText(widget, "Il livello «Completo» mostra le posizioni.", 8, palette.secondary, false);
}

function addFooter(widget, palette, result, data, sourceLabel, compact) {
  const footer = widget.addStack();
  footer.layoutHorizontally();
  const stampIso = result.live ? data.generated_at : result.saved_at;
  let stamp = result.live ? `Aggiornato ${timeText(stampIso)}` : `Salvato ${timeText(stampIso)}`;
  if (!result.live) stamp += compact ? " · chiusa" : " · Cifra chiusa";
  const left = addText(footer, stamp, 8, palette.secondary, false);
  left.minimumScaleFactor = 0.55;
  footer.addSpacer(4);
  const right = addText(footer, sourceLabel, 8, palette.accent, true);
  right.minimumScaleFactor = 0.55;
}

async function build(family, options) {
  const palette = makePalette(options.theme);
  const widget = new ListWidget();
  applyBackground(widget, palette);
  const small = family === "small";
  const medium = family === "medium";
  const compact = small || medium;
  widget.setPadding(small ? 11 : 13, small ? 12 : 15, small ? 9 : 11, small ? 12 : 15);
  widget.url = "cifra://portfolio";

  let result = null;
  let error = null;
  try {
    result = await fetchSnapshot();
  } catch (cause) {
    error = cause;
    result = readCache();
  }
  if (!result || !result.data || !result.data.portfolio) {
    setupHint(
      widget,
      palette,
      "Portafoglio",
      error ? String(error.message || error) : "Nessun dato: apri Cifra e attiva il consenso.",
    );
    return widget;
  }

  const data = result.data;
  const portfolio = data.portfolio;
  const base = data.currency || "EUR";
  const holdings = Array.isArray(portfolio.holdings) ? portfolio.holdings : null;
  const width = contentWidth(family);

  let view = {
    value_minor: Number(portfolio.value_minor) || 0,
    gain_minor: Number(portfolio.gain_minor) || 0,
    gain_pct: 0,
    holdings: [],
    liveCount: 0,
    cacheCount: 0,
    failedCount: 0,
    yahooStamp: null,
    cacheStamp: null,
  };
  if (holdings) {
    view = await enrichPortfolio(portfolio, base);
  } else {
    const cost = (Number(portfolio.value_minor) || 0) - (Number(portfolio.gain_minor) || 0);
    view.gain_pct = cost > 0 ? (view.gain_minor / cost) * 100 : 0;
  }
  view.holdings = view.holdings.map(function (item) {
    item.baseCurrency = base;
    return item;
  });

  const live = result.live === true;
  const header = widget.addStack();
  header.layoutHorizontally();
  addText(header, "PORTAFOGLIO", 9, palette.secondary, true);
  header.addSpacer();
  if (holdings && view.holdings.length > 0) {
    addText(header, `${view.holdings.length} posizioni`, 8, palette.secondary, false);
  }

  widget.addSpacer(2);
  addText(widget, formatMinor(view.value_minor, base), small ? 21 : medium ? 25 : 30, palette.primary, true);

  const trend = trendInfo(portfolio.series);
  const gainRow = widget.addStack();
  gainRow.layoutHorizontally();
  const gainColor = view.gain_minor >= 0 ? palette.positive : palette.negative;
  const gain = gainRow.addText(`${signedMoney(view.gain_minor, base)}  ${signedPct(view.gain_pct)}`);
  gain.font = Font.semiboldMonospacedSystemFont(compact ? 10 : 11);
  gain.textColor = gainColor;
  gain.lineLimit = 1;
  gain.minimumScaleFactor = 0.7;
  if (trend && !small) {
    gainRow.addSpacer();
    addText(gainRow, `${signedPct(trend.pct)} · ${trend.points} sett.`, compact ? 8 : 9, palette.secondary, false);
  }

  if (trend && !small && addSparkline(widget, portfolio.series, width, medium ? 16 : family === "extraLarge" ? 30 : 26, view.gain_minor >= 0 ? palette.positive : palette.negative)) {
    if (!compact) {
      widget.addSpacer(2);
      const sign = trend.delta > 0 ? "+" : "";
      addText(
        widget,
        `${sign}${formatMinor(trend.delta, base)} in ${trend.points} settimane`,
        9,
        palette.secondary,
        false,
      );
    }
  }

  widget.addSpacer(compact ? 4 : 7);

  if (!holdings) {
    addText(
      widget,
      data.level === "completo"
        ? "Nessuna posizione nell'archivio."
        : "Livello attuale: solo valore totale. Scegli «Completo» in Cifra.",
      compact ? 9 : 10,
      palette.secondary,
      false,
    );
  } else if (view.holdings.length === 0) {
    addText(widget, "Nessuna posizione nell'archivio.", compact ? 9 : 10, palette.secondary, false);
  } else {
    const limit = small ? 1 : medium ? 2 : 6;
    if (!compact) {
      addText(widget, "COMPOSIZIONE", 8, palette.secondary, true);
      widget.addSpacer(5);
    }
    const shown = view.holdings.slice(0, limit);
    for (let i = 0; i < shown.length; i++) {
      addHoldingRow(widget, shown[i], palette, i, width, compact);
      widget.addSpacer(compact ? 4 : 6);
    }
    if (view.holdings.length > limit) {
      addText(widget, `+${view.holdings.length - limit} altre posizioni`, 8, palette.secondary, false);
    }
  }

  widget.addSpacer();
  let sourceLabel = "Archivio";
  if (view.liveCount > 0) sourceLabel = `Yahoo ${timeText(view.yahooStamp)}`;
  else if (view.cacheCount > 0) {
    sourceLabel = `Cache Yahoo${view.cacheStamp ? " " + timeText(view.cacheStamp) : ""}`;
  } else if (view.failedCount > 0) sourceLabel = "Yahoo assente";
  addFooter(widget, palette, result, data, sourceLabel, compact);

  if (!live && error && !compact) {
    addText(widget, String(error.message || error), 8, palette.secondary, false);
  }
  return widget;
}

const family = config.widgetFamily || "medium";
const options = parseOptions(config.widgetParameter);
const widget = await build(family, options);
// iOS decide quando eseguire davvero: 15 minuti è il minimo tipico.
widget.refreshAfterDate = new Date(Date.now() + 15 * 60 * 1000);
if (config.runsInWidget) {
  Script.setWidget(widget);
} else if (family === "extraLarge" && widget.presentExtraLarge) {
  await widget.presentExtraLarge();
} else if (family === "large") {
  await widget.presentLarge();
} else if (family === "small") {
  await widget.presentSmall();
} else {
  await widget.presentMedium();
}
Script.complete();
