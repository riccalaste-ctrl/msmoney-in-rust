// Cifra · Liquidità — widget 2×2, 2×4 e grande per Scriptable (iOS)
//
// 1. In Cifra: Altro > Dati per Scriptable, scegli un livello, copia URL e
//    token e seleziona i conti preferiti.
// 2. In Scriptable: nuovo script, incolla questo file, sostituisci le due righe
//    qui sotto con i valori copiati (i pulsanti «Copia» dell'app li inseriscono
//    già).
// 3. Parametro del widget (facoltativo), per esempio:
//      tema=vetro; conti=Conto corrente, Risparmio
//    tema: auto (segue chiaro/scuro di iOS), chiaro, scuro, vetro (traslucido).
//    conti: nomi separati da virgola; senza parametro usa i preferiti salvati
//    nell'app.
// 4. Home > tieni premuto > + > Scriptable > scegli script e dimensione.
//
// Il totale somma SEMPRE tutti i conti di liquidità, anche quelli non mostrati.
// Se Cifra è chiusa mostra l'ultima risposta salvata con l'ora: nessun numero
// inventato.

const CIFRA_URL = "__CIFRA_URL__";
const CIFRA_TOKEN = "__CIFRA_TOKEN__";
const CACHE_NAME = "cifra-liquidita-cache.json";
const THEMES = ["auto", "chiaro", "scuro", "vetro"];

// ---------------------------------------------------------------- parametri
function parseOptions(raw) {
  const options = { theme: "auto", accounts: [] };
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
    const value = part.slice(eq + 1).trim();
    if (key === "tema" || key === "theme") {
      const theme = value.toLowerCase();
      if (THEMES.indexOf(theme) !== -1) options.theme = theme;
    } else if (key === "conti" || key === "accounts") {
      options.accounts = value
        .split(",")
        .map(function (name) {
          return name.trim();
        })
        .filter(function (name) {
          return name.length > 0;
        });
    }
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
    border: pick("#ffffff", "#ffffff", glass ? 0.58 : 0.2, glass ? 0.24 : 0.1),
    row: pick("#ffffff", "#ffffff", glass ? 0.26 : 0.5, glass ? 0.08 : 0.06),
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
function resolveAccounts(allAccounts, options, preferred) {
  const chosen = [];
  const missing = [];
  const seen = {};
  function add(account) {
    if (!account || seen[account.name]) return;
    seen[account.name] = true;
    chosen.push(account);
  }
  function find(name) {
    const needle = String(name || "").trim().toLowerCase();
    for (let i = 0; i < allAccounts.length; i++) {
      if (String(allAccounts[i].name || "").trim().toLowerCase() === needle) return allAccounts[i];
    }
    return null;
  }
  if (options.accounts.length > 0) {
    for (let i = 0; i < options.accounts.length; i++) {
      const found = find(options.accounts[i]);
      if (found) add(found);
      else missing.push(options.accounts[i]);
    }
    return { chosen: chosen, missing: missing };
  }
  if (Array.isArray(preferred)) {
    for (let i = 0; i < preferred.length; i++) {
      add(find(preferred[i]));
    }
  }
  if (chosen.length === 0) {
    // Ripiego: i più capienti (il server li manda già ordinati), poi i più usati.
    const ranked = allAccounts.slice().sort(function (a, b) {
      const balance = (Number(b.balance_minor) || 0) - (Number(a.balance_minor) || 0);
      if (balance !== 0) return balance;
      return (Number(b.transaction_count) || 0) - (Number(a.transaction_count) || 0);
    });
    for (let i = 0; i < ranked.length && i < 4; i++) add(ranked[i]);
  }
  return { chosen: chosen, missing: missing };
}

function setupHint(widget, palette, title, detail) {
  addText(widget, title, 10, palette.secondary, true);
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

  if (!result || !result.data || !result.data.liquidity) {
    setupHint(
      widget,
      palette,
      "Liquidità",
      error ? String(error.message || error) : "Nessun dato: apri Cifra e attiva il consenso.",
    );
    return widget;
  }

  const data = result.data;
  const liquidity = data.liquidity;
  const currency = data.currency || "EUR";
  const total = liquidity.total_minor || 0;
  const totalText = liquidity.total_text || formatMinor(total, currency);
  const allAccounts = Array.isArray(liquidity.accounts) ? liquidity.accounts : null;
  const preferred = Array.isArray(liquidity.preferred) ? liquidity.preferred : [];

  const header = widget.addStack();
  header.layoutHorizontally();
  addText(header, "LIQUIDITÀ", 9, palette.secondary, true);
  header.addSpacer();
  if (allAccounts && allAccounts.length > 0) {
    addText(header, `${allAccounts.length} conti`, 8, palette.secondary, false);
  }

  widget.addSpacer(2);
  addText(widget, totalText, small ? 22 : family === "medium" ? 25 : 27, palette.primary, true);
  addText(widget, "totale su tutti i conti", 9, palette.secondary, false);
  widget.addSpacer(small || family === "medium" ? 5 : 7);

  if (!allAccounts) {
    addText(widget, data.level === "totali" ? "Livello: solo totale" : "Conti non esposti", 9, palette.secondary, false);
  } else if (allAccounts.length === 0) {
    addText(widget, "Nessun conto di liquidità nell'archivio.", 9, palette.secondary, false);
  } else {
    const resolved = resolveAccounts(allAccounts, options, preferred);
    const limit = family === "small" ? 2 : family === "medium" ? 4 : 7;
    const shown = resolved.chosen.slice(0, limit);
    if (shown.length === 0) {
      addText(widget, "Nessun conto corrisponde al parametro.", 9, palette.secondary, false);
      if (resolved.missing.length > 0) {
        addText(widget, `Non trovati: ${resolved.missing.join(", ")}`, 8, palette.secondary, false);
      }
    }
    for (let i = 0; i < shown.length; i++) {
      const account = shown[i];
      const row = widget.addStack();
      row.layoutHorizontally();
      const left = row.addStack();
      left.layoutVertically();
      addText(left, account.name || "Conto", small ? 10 : 11, palette.primary, false);
      if (!small && family !== "medium" && Number(account.transaction_count) > 0) {
        addText(left, `${account.transaction_count} movimenti`, 7, palette.secondary, false);
      }
      row.addSpacer(6);
      const value = row.addText(account.balance_text || formatMinor(account.balance_minor, currency));
      value.font = Font.semiboldMonospacedSystemFont(small ? 10 : 11);
      value.textColor = palette.primary;
      value.lineLimit = 1;
      value.minimumScaleFactor = 0.65;
      widget.addSpacer(small ? 2 : family === "medium" ? 2 : 3);
    }
    if (resolved.chosen.length > shown.length && !small) {
      addText(widget, `+${resolved.chosen.length - shown.length} altri conti`, 8, palette.secondary, false);
    }
    if (resolved.missing.length > 0 && !small) {
      addText(widget, `Non trovati: ${resolved.missing.join(", ")}`, 8, palette.secondary, false);
    }
  }

  widget.addSpacer();
  const footer = widget.addStack();
  footer.layoutHorizontally();
  const stampIso = result.live ? data.generated_at : result.saved_at;
  const stampLabel = result.live ? `Aggiornato ${timeText(stampIso)}` : `Salvato ${timeText(stampIso)}`;
  let stamp = stampLabel;
  if (!result.live) stamp = `${stampLabel}${small ? " · chiusa" : " · Cifra chiusa"}`;
  const leftStamp = addText(footer, stamp, 8, palette.secondary, false);
  leftStamp.minimumScaleFactor = 0.55;
  footer.addSpacer();
  if (!result.live) {
    addText(footer, "Cache", 8, palette.accent, true);
  } else if (error) {
    addText(footer, "Cache", 8, palette.accent, true);
  }
  if (error && !result.live && !small) {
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
