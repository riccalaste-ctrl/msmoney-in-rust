// Cifra · Patrimonio — widget piccolo, 2×4 o grande per Scriptable (iOS)
//
// Somma la liquidità di tutti i conti (anche quelli non mostrati) e il valore
// del portafoglio. Funziona anche con il livello «Solo totali»: in quel caso
// non mostra nomi di conti.
//
// 1. In Cifra: Altro > Dati per Scriptable, scegli un livello e copia URL e
//    token (i pulsanti «Copia» li inseriscono già).
// 2. In Scriptable: nuovo script, incolla questo file, sostituisci le due righe
//    qui sotto con i valori copiati.
// 3. Parametro del widget (facoltativo): tema=auto | chiaro | scuro | vetro.
// 4. Aggiungi il widget, dimensione piccola, media o grande.

const CIFRA_URL = "__CIFRA_URL__";
const CIFRA_TOKEN = "__CIFRA_TOKEN__";
const CACHE_NAME = "cifra-patrimonio-cache.json";
const THEMES = ["auto", "chiaro", "scuro", "vetro"];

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
    accent: pick("#0a7f5a", "#3ddc97"),
    positive: pick("#0a7f5a", "#3ddc97"),
    negative: pick("#b3261e", "#ff6b6b"),
    track: pick("#000000", "#ffffff", 0.1, 0.16),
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
    const saved = parsed.saved_at || new Date().toISOString();
    return { data: parsed.data, saved_at: saved, live: false };
  } catch (error) {
    return null;
  }
}

function writeCache(data) {
  try {
    const fm = FileManager.local();
    fm.writeString(cachePath(), JSON.stringify({ saved_at: new Date().toISOString(), data: data }));
  } catch (error) {
    // La cache è un aiuto, non un requisito.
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

// ---------------------------------------------------------------- widget
function preferredAccounts(data) {
  const liquidity = data.liquidity || {};
  const accounts = Array.isArray(liquidity.accounts) ? liquidity.accounts : null;
  if (!accounts) return [];
  const preferredNames = Array.isArray(liquidity.preferred) ? liquidity.preferred : [];
  const chosen = [];
  const seen = {};
  function find(name) {
    const needle = String(name || "").trim().toLowerCase();
    for (let i = 0; i < accounts.length; i++) {
      if (String(accounts[i].name || "").trim().toLowerCase() === needle) return accounts[i];
    }
    return null;
  }
  for (let i = 0; i < preferredNames.length; i++) {
    const account = find(preferredNames[i]);
    if (account && !seen[account.name]) {
      seen[account.name] = true;
      chosen.push(account);
    }
  }
  if (chosen.length === 0) {
    for (let i = 0; i < accounts.length && i < 2; i++) chosen.push(accounts[i]);
  }
  return chosen;
}

function setupHint(widget, palette, detail) {
  addText(widget, "Patrimonio", 10, palette.secondary, true);
  widget.addSpacer(6);
  addText(widget, "Apri Cifra", 18, palette.primary, true);
  addText(widget, detail, 9, palette.secondary, false);
  widget.addSpacer();
  addText(widget, "Tocca per aprire Cifra.", 8, palette.secondary, false);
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
  if (!result || !result.data || !result.data.liquidity || !result.data.portfolio) {
    setupHint(
      widget,
      palette,
      error ? String(error.message || error) : "Attiva il consenso in Altro > Dati per Scriptable.",
    );
    return widget;
  }

  const data = result.data;
  const currency = data.currency || "EUR";
  const liquidityTotal = Number(data.liquidity.total_minor) || 0;
  const portfolioValue = Number(data.portfolio.value_minor) || 0;
  const total = liquidityTotal + portfolioValue;
  const gainMinor = Number(data.portfolio.gain_minor) || 0;
  const cost = portfolioValue - gainMinor;
  const gainPct = cost > 0 ? (gainMinor / cost) * 100 : 0;

  const header = widget.addStack();
  header.layoutHorizontally();
  addText(header, "PATRIMONIO", 9, palette.secondary, true);
  header.addSpacer();
  addText(header, "liquidità + portafoglio", 8, palette.secondary, false);

  widget.addSpacer(2);
  addText(widget, formatMinor(total, currency), small ? 21 : medium ? 24 : 28, palette.primary, true);
  widget.addSpacer(small ? 6 : medium ? 7 : 9);

  const rows = [
    ["Liquidità", data.liquidity.total_text || formatMinor(liquidityTotal, currency)],
    ["Portafoglio", data.portfolio.value_text || formatMinor(portfolioValue, currency)],
  ];
  for (let i = 0; i < rows.length; i++) {
    const row = widget.addStack();
    row.layoutHorizontally();
    addText(row, rows[i][0], compact ? 10 : 11, palette.secondary, false);
    row.addSpacer();
    const value = row.addText(rows[i][1]);
    value.font = Font.semiboldMonospacedSystemFont(compact ? 10 : 11);
    value.textColor = palette.primary;
    value.lineLimit = 1;
    value.minimumScaleFactor = 0.7;
    widget.addSpacer(3);
  }

  if (gainMinor !== 0 || portfolioValue > 0) {
    const gainText = formatMinor(gainMinor, currency);
    const gain = addText(
      widget,
      `${gainMinor > 0 ? "+" : ""}${gainText}  ${signedPct(gainPct)}`,
      compact ? 9 : 10,
      gainMinor >= 0 ? palette.positive : palette.negative,
      false,
    );
    gain.lineLimit = 1;
  }

  if (!small) {
    const accounts = preferredAccounts(data);
    widget.addSpacer(medium ? 4 : 6);
    if (accounts.length === 0) {
      addText(
        widget,
        data.level === "totali" ? "Livello: solo totale, nessun nome di conto." : "Nessun conto di liquidità.",
        8,
        palette.secondary,
        false,
      );
    } else {
      const limit = medium ? 2 : 4;
      const shown = accounts.slice(0, limit);
      for (let i = 0; i < shown.length; i++) {
        const account = shown[i];
        const row = widget.addStack();
        row.layoutHorizontally();
        const name = addText(row, account.name || "Conto", 9, palette.secondary, false);
        name.lineLimit = 1;
        row.addSpacer(4);
        const value = row.addText(account.balance_text || formatMinor(account.balance_minor, currency));
        value.font = Font.semiboldMonospacedSystemFont(9);
        value.textColor = palette.primary;
        value.lineLimit = 1;
        value.minimumScaleFactor = 0.7;
        if (!medium && Number(account.transaction_count) > 0) {
          row.addSpacer(4);
          addText(row, `${account.transaction_count} mov.`, 8, palette.secondary, false);
        }
        widget.addSpacer(2);
      }
    }
  }

  widget.addSpacer();
  const footer = widget.addStack();
  footer.layoutHorizontally();
  const stampIso = result.live ? data.generated_at : result.saved_at;
  let stamp = result.live ? `Aggiornato ${timeText(stampIso)}` : `Salvato ${timeText(stampIso)}`;
  if (!result.live) stamp += compact ? " · chiusa" : " · Cifra chiusa";
  const left = addText(footer, stamp, 8, palette.secondary, false);
  left.minimumScaleFactor = 0.55;
  footer.addSpacer();
  if (!result.live) addText(footer, "Cache", 8, palette.accent, true);
  if (error && !result.live && !compact) {
    addText(widget, String(error.message || error), 8, palette.secondary, false);
  }
  return widget;
}

const family = config.widgetFamily || "small";
const options = parseOptions(config.widgetParameter);
const widget = await build(family, options);
widget.refreshAfterDate = new Date(Date.now() + 15 * 60 * 1000);
if (config.runsInWidget) {
  Script.setWidget(widget);
} else if (family === "extraLarge" && widget.presentExtraLarge) {
  await widget.presentExtraLarge();
} else if (family === "large") {
  await widget.presentLarge();
} else if (family === "medium") {
  await widget.presentMedium();
} else {
  await widget.presentSmall();
}
Script.complete();
