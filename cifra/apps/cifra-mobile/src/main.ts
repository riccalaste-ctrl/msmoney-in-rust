// Interfaccia di Cifra Mobile: sblocco, cattura da più canali, coda, conti,
// importazione, ricorrenze e registro. Nessuna logica di dominio: tutto passa
// da `api.ts` (comandi Tauri, oppure mock in sviluppo).
import * as api from "./api";

const app = document.getElementById("app")!;

if (api.demoMode) {
  document.body.classList.add("demo-mode");
  const bar = document.createElement("p");
  bar.className = "demo";
  bar.textContent = "Anteprima browser: vault e dati finti, nessun file reale";
  document.body.prepend(bar);
}

type Screen =
  | "home"
  | "queue"
  | "import"
  | "more"
  | "accounts"
  | "recurring"
  | "favorites"
  | "text"
  | "voice"
  | "receipt"
  | "share";

const SOURCES: { value: string; label: string }[] = [
  { value: "text", label: "Testo" },
  { value: "voice", label: "Voce" },
  { value: "widget_quick", label: "Widget: + Spesa" },
  { value: "widget_favorite", label: "Preferito" },
  { value: "receipt", label: "Scontrino" },
  { value: "share", label: "Condivisione" },
  { value: "import", label: "Import" },
  { value: "watch", label: "Orologio" },
];

const CHANNELS: { id: api.ChannelId; label: string; note: string }[] = [
  { id: "widget", label: "Widget e scorciatoie", note: "Solo pulsanti; nessun dato mostrato" },
  { id: "text", label: "Testo e incolla", note: "Grammatica locale" },
  { id: "voice", label: "Voce", note: "Solo dettatura sul dispositivo" },
  { id: "receipt", label: "Scontrino e OCR", note: "Immagine non conservata" },
  { id: "share", label: "Condivisione dal sistema", note: "Share Extension e share target" },
  { id: "import", label: "Importazione estratti conto", note: "Anteprima e duplicati" },
  { id: "watch", label: "Orologio", note: "Fase successiva (M7)" },
];

let status: api.VaultStatus | null = null;
let queue: api.QueueView = { events: [], issues: [] };
let accounts: api.Account[] = [];
let mappings: api.Mapping[] = [];
let favorites: api.Favorite[] = [];
let settings: api.Settings | null = null;
let log: api.LogEntry[] = [];
let importRows: api.ImportRow[] = [];
let importSelection = new Set<string>();
let recurringItems: api.RecurringItem[] = [];
let extrasUnavailable = false;

let screen: Screen = "home";
let recovery: string | null = null;
let message: { kind: "ok" | "err"; text: string } | null = null;
let parsed: api.ParsedCapture | null = null;
let ocrText = "";
let voicePhase: "idle" | "listening" | "done" = "idle";
let voiceTranscript = "";
let clearArmed = false;

function esc(text: string): string {
  return text.replace(/[&<>"']/g, (char) => `&#${char.charCodeAt(0)};`);
}

function money(minor: number, currency: string): string {
  const formatted = (Math.abs(minor) / 100).toLocaleString("it-IT", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  });
  return `${formatted} ${currency}`;
}

function signedMoney(minor: number, currency: string): string {
  return `${minor > 0 ? "+" : "−"}${money(minor, currency)}`;
}

function date(iso: string): string {
  const parsedDate = new Date(iso);
  if (Number.isNaN(parsedDate.getTime())) return iso;
  return parsedDate.toLocaleString("it-IT", {
    day: "2-digit",
    month: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

function day(iso: string): string {
  const parsedDate = new Date(iso);
  if (Number.isNaN(parsedDate.getTime())) return iso;
  return parsedDate.toLocaleDateString("it-IT", { day: "2-digit", month: "2-digit", year: "2-digit" });
}

function sourceLabel(value: string): string {
  return SOURCES.find((entry) => entry.value === value)?.label ?? value;
}

function messageHtml(): string {
  if (!message) return "";
  return `<p class="${message.kind === "ok" ? "ok" : "alert"}" role="status">${esc(message.text)}</p>`;
}

function note(text: string): string {
  return `<p class="hint">${esc(text)}</p>`;
}

function header(back: Screen | null): string {
  const unlocked = status?.unlocked === true;
  return `
    <header class="top">
      ${
        back
          ? `<button class="icon" data-act="nav" data-screen="${back}" aria-label="Indietro">‹</button>
             <span class="brand small">Cifra</span>`
          : `<span class="brand">Cifra</span>`
      }
      ${unlocked ? `<button class="ghost" data-act="lock">Blocca</button>` : ""}
    </header>`;
}

function navBar(): string {
  if (!status?.unlocked) return "";
  if (!["home", "queue", "import", "more"].includes(screen)) return "";
  const items: { screen: Screen; label: string; mark: string }[] = [
    { screen: "home", label: "Aggiungi", mark: "＋" },
    { screen: "queue", label: "Coda", mark: "☰" },
    { screen: "import", label: "Importa", mark: "⇩" },
    { screen: "more", label: "Altro", mark: "…" },
  ];
  return `<nav class="tabs">${items
    .map(
      (item) => `
    <button class="tab ${screen === item.screen ? "on" : ""}" data-act="nav" data-screen="${item.screen}">
      <span class="tab-mark" aria-hidden="true">${item.mark}</span>
      <span class="tab-label">${item.label}</span>
      ${item.screen === "queue" && queue.events.length > 0 ? `<span class="tab-count">${queue.events.length}</span>` : ""}
    </button>`,
    )
    .join("")}</nav>`;
}

function renderGate(): void {
  const exists = status?.exists === true;
  app.innerHTML = `
    <section class="gate">
      <span class="brand big">Cifra</span>
      <h1>${exists ? "Sblocca l'archivio" : "Crea l'archivio"}</h1>
      <p class="muted">${
        exists
          ? "Le chiavi restano sul telefono. Nessun server, nessun cloud."
          : "Password locale con Argon2id. Ricevi una chiave di recupero: senza di essa i dati non si recuperano se cambi firma dell'app."
      }</p>
      ${messageHtml()}
      <form data-form="${exists ? "unlock" : "create"}" class="card">
        <label>Password
          <input type="password" name="password" required minlength="8" autocomplete="${
            exists ? "current-password" : "new-password"
          }" />
        </label>
        ${
          exists
            ? ""
            : `<label>Ripeti la password
                 <input type="password" name="confirm" required minlength="8" autocomplete="new-password" />
               </label>`
        }
        <button type="submit">${exists ? "Sblocca" : "Crea archivio"}</button>
      </form>
      ${api.demoMode ? note("Anteprima: la password resta nella memoria della pagina e sparisce al ricaricamento.") : ""}
    </section>`;
}

function renderRecovery(): void {
  app.innerHTML = `
    <section class="gate">
      <span class="brand big">Cifra</span>
      <h1>Chiave di recupero</h1>
      <p class="muted">Copiala ora e conservala fuori dal telefono. Non viene mostrata di nuovo.</p>
      <pre class="key">${esc(recovery ?? "")}</pre>
      <label class="check">
        <input type="checkbox" data-recovery-ack />
        <span>L'ho salvata: senza non posso recuperare l'archivio.</span>
      </label>
      <button data-act="recovery-done" disabled>Continua</button>
    </section>`;
}

function accountOptions(selected: string | null): string {
  return `<option value="" ${selected ? "" : "selected"}>Da assegnare</option>${accounts
    .map(
      (account) =>
        `<option value="${esc(account.id)}" ${selected === account.id ? "selected" : ""}>${esc(account.name)}</option>`,
    )
    .join("")}`;
}

function favoriteChips(): string {
  if (favorites.length === 0) return "";
  return `
    <section class="chips-block">
      <div class="title-row"><h2>Preferiti</h2><button class="link" data-act="nav" data-screen="favorites">Gestisci</button></div>
      <div class="chips">
        ${favorites
          .map(
            (favorite) =>
              `<button class="chip" data-act="fav-add" data-id="${esc(favorite.id)}">${esc(favorite.label)} · ${esc(
                money(favorite.amount_minor, favorite.currency),
              )}</button>`,
          )
          .join("")}
      </div>
    </section>`;
}

function homeScreen(): string {
  return `
    ${messageHtml()}
    <section class="card">
      <h1>Cattura rapida</h1>
      <p class="muted">L'evento viene cifrato e messo in coda. Nulla esce dal dispositivo.</p>
      <form data-form="capture">
        <div class="row">
          <label>Importo
            <input name="amount" inputmode="decimal" placeholder="12,34" required />
          </label>
          <label>Valuta
            <select name="currency">
              <option value="EUR">EUR</option>
              <option value="USD">USD</option>
              <option value="CHF">CHF</option>
              <option value="GBP">GBP</option>
            </select>
          </label>
        </div>
        <label>Esercente
          <input name="merchant" placeholder="Bar Roma" maxlength="120" />
        </label>
        <div class="row stack">
          <label>Movimento
            <select name="kind">
              <option value="expense">Uscita</option>
              <option value="income">Entrata</option>
            </select>
          </label>
          <label>Conto
            <select name="account">${accountOptions(null)}</select>
          </label>
        </div>
        <label class="check">
          <input type="checkbox" name="final_now" />
          <span>Già confermato (stato definitivo)</span>
        </label>
        <label class="check">
          <input type="checkbox" name="save_favorite" />
          <span>Salva come preferito</span>
        </label>
        <button type="submit">Metti in coda</button>
      </form>
      <p class="fingerprint">Chiave widget: ${esc((status?.capture_public ?? "").slice(0, 24))}…</p>
    </section>

    <section class="card">
      <h2>Canali di inserimento</h2>
      <p class="muted">Stessa coda cifrata per widget, voce, testo, scontrino e condivisione.</p>
      <div class="grid">
        <button class="tile" data-act="nav" data-screen="voice"><span aria-hidden="true">◉</span>Voce</button>
        <button class="tile" data-act="nav" data-screen="text"><span aria-hidden="true">✎</span>Testo o incolla</button>
        <button class="tile" data-act="nav" data-screen="receipt"><span aria-hidden="true">▤</span>Scontrino</button>
        <button class="tile" data-act="nav" data-screen="share"><span aria-hidden="true">↗</span>Condivisione</button>
      </div>
    </section>
    ${favoriteChips()}`;
}

function queueScreen(): string {
  return `
    ${messageHtml()}
    <section class="card">
      <div class="title-row">
        <h1>Da confermare</h1>
        <span class="badge">${queue.events.length}</span>
      </div>
      <p class="muted">Gli eventi spariscono solo dopo la conferma. Il widget non mostra mai saldi.</p>
      ${
        queue.events.length === 0
          ? `<p class="empty">Nessun evento in coda.</p>`
          : queue.events
              .map(
                (event) => `
        <article class="event">
          <div class="event-main">
            <strong class="${event.amount_minor > 0 ? "pos" : ""}">${esc(
              signedMoney(event.amount_minor, event.currency),
            )}</strong>
            <span class="merchant">${esc(event.merchant ?? "Senza esercente")}</span>
            <span class="meta">${esc(sourceLabel(event.source))}${
              event.account ? ` · ${esc(event.account)}` : ""
            } · <span class="nowrap">${esc(date(event.occurred_at))}</span></span>
            <span class="meta">${event.state === "final" ? "definitivo" : "provvisorio"}${
              event.category ? ` · ${esc(event.category)}` : ""
            }</span>
          </div>
          <button class="ghost" data-act="ack" data-id="${esc(event.id)}">Conferma</button>
        </article>`,
              )
              .join("")
      }
    </section>
    ${
      queue.issues.length > 0
        ? `<section class="card issues">
             <h2>Eventi illeggibili</h2>
             <p class="muted">File manomessi o con chiave diversa: restano in coda, non vengono cancellati.</p>
             ${queue.issues.map((issue) => `<p class="alert">${esc(issue.file)}: ${esc(issue.reason)}</p>`).join("")}
           </section>`
        : ""
    }
    <section class="card">
      <h2>Pulizia</h2>
      <p class="muted">Svuotare la coda scarta gli eventi non confermati. L'operazione non si annulla.</p>
      <button class="danger" data-act="clear-queue">${clearArmed ? "Conferma svuotamento" : "Svuota coda"}</button>
    </section>`;
}

function importScreen(): string {
  const selected = importRows.filter((row) => importSelection.has(row.id));
  return `
    ${messageHtml()}
    <section class="card">
      <h1>Importa estratto conto</h1>
      <p class="muted">CSV, QIF, OFX, CAMT.053 e MT940 si leggono sul telefono. Anteprima prima di importare.</p>
      <div class="row">
        <button class="ghost" data-act="import-sample">Carica esempio</button>
        <label class="file-btn">Scegli file<input type="file" accept=".csv,.qif,.ofx,.xml,.txt" hidden /></label>
      </div>
      ${
        importRows.length === 0
          ? `<p class="empty">Nessuna riga caricata.</p>`
          : `<div class="title-row">
               <h2>Righe lette</h2>
               <span class="badge">${importRows.length}</span>
             </div>
             <p class="hint">Duplicati e righe sospette sono segnalati. Togli la spunta per escluderli.</p>
             <ul class="rows">
               ${importRows
                 .map(
                   (row) => `
               <li class="row-item">
                 <label class="check">
                   <input type="checkbox" data-import="${esc(row.id)}" ${importSelection.has(row.id) ? "checked" : ""} />
                   <span class="row-text">
                     <strong>${esc(money(row.amount_minor, row.currency))}</strong>
                     <span>${esc(row.merchant)}</span>
                     <span class="meta">${esc(day(row.date))}${
                       row.duplicate ? ` · <span class="tag">duplicato</span>` : ""
                     }${row.suspicious ? ` · <span class="tag warn">sospetto</span>` : ""}</span>
                   </span>
                 </label>
               </li>`,
                 )
                 .join("")}
             </ul>
             <button data-act="import-commit" ${selected.length === 0 ? "disabled" : ""}>
               Importa ${selected.length} righe
             </button>`
      }
    </section>
    ${
      recurringItems.length > 0
        ? `<section class="card">
             <div class="title-row"><h2>Ricorrenze rilevate</h2><button class="link" data-act="nav" data-screen="recurring">Dettagli</button></div>
             <p class="muted">Spese attese confermate dall'import successivo.</p>
             ${recurringItems
               .slice(0, 3)
               .map(
                 (item) =>
                   `<p class="recurring">${esc(item.label)} · ${esc(money(item.amount_minor, "EUR"))} · ${esc(
                     item.cadence,
                   )}</p>`,
               )
               .join("")}
           </section>`
        : ""
    }`;
}

function moreScreen(): string {
  if (!settings) {
    return `${messageHtml()}<section class="card"><h1>Altro</h1><p class="muted">${
      extrasUnavailable ? "Impostazioni disponibili solo nell'anteprima browser (M2)." : "Caricamento…"
    }</p></section>`;
  }
  const current = settings;
  return `
    ${messageHtml()}
    <section class="card">
      <h1>Conti e sorgenti</h1>
      <p class="muted">Mappa sorgente → conto. Le sorgenti non mappate finiscono in "Da assegnare".</p>
      <button class="ghost wide" data-act="nav" data-screen="accounts">Apri i conti</button>
    </section>

    <section class="card">
      <h1>Canali</h1>
      ${CHANNELS.map(
        (channel) => `
        <label class="switch-row">
          <span class="switch-text"><strong>${channel.label}</strong><span class="meta">${channel.note}</span></span>
          <input type="checkbox" role="switch" data-setting="channel" data-channel="${channel.id}" ${
            current.channels[channel.id] ? "checked" : ""
          } />
        </label>`,
      ).join("")}
      <label class="switch-row">
        <span class="switch-text"><strong>Salvataggio diretto</strong><span class="meta">Voce e testo senza conferma</span></span>
        <input type="checkbox" role="switch" data-setting="direct_save" ${current.direct_save ? "checked" : ""} />
      </label>
      <label class="switch-row disabled">
        <span class="switch-text"><strong>Widget con dati</strong><span class="meta">Disattivato per scelta: il widget mostra solo pulsanti</span></span>
        <input type="checkbox" role="switch" disabled ${current.show_widget_data ? "checked" : ""} />
      </label>
    </section>

    <section class="card">
      <div class="title-row"><h2>Registro eventi</h2><span class="badge">${log.length}</span></div>
      <p class="muted">Trasparenza: cosa è entrato, cosa è stato confermato, cosa è cambiato.</p>
      ${
        log.length === 0
          ? `<p class="empty">Nessun evento registrato.</p>`
          : `<ul class="log">${log
              .slice(0, 12)
              .map(
                (entry) =>
                  `<li><span class="meta">${esc(date(entry.at))}</span><span>${esc(entry.text)}</span></li>`,
              )
              .join("")}</ul>`
      }
    </section>

    <section class="card">
      <h2>Archivio</h2>
      <p class="fingerprint">Chiave widget: ${esc((status?.capture_public ?? "").slice(0, 24))}…</p>
      <button class="danger" data-act="lock">Blocca l'archivio</button>
    </section>`;
}

function accountsScreen(): string {
  return `
    ${messageHtml()}
    <section class="card">
      <h1>Conti</h1>
      ${
        accounts.length === 0
          ? `<p class="empty">Nessun conto.</p>`
          : `<ul class="list">${accounts
              .map(
                (account) =>
                  `<li><span class="grow"><strong>${esc(account.name)}</strong><span class="meta">${esc(
                    account.detail,
                  )}</span></span></li>`,
              )
              .join("")}</ul>`
      }
      <form data-form="account">
        <label>Nome conto<input name="name" placeholder="Carta Mastercard" maxlength="80" required /></label>
        <label>Dettaglio<input name="detail" placeholder="•• 4321" maxlength="80" /></label>
        <button type="submit">Aggiungi conto</button>
      </form>
    </section>
    <section class="card">
      <h2>Sorgenti</h2>
      <p class="muted">Ogni sorgente ricorda il conto scelto alla prima occorrenza.</p>
      ${mappings
        .map(
          (mapping) => `
        <label class="map-row">
          <span>${esc(mapping.source)}</span>
          <select data-source="${esc(mapping.source)}">${accountOptions(mapping.account_id)}</select>
        </label>`,
        )
        .join("")}
    </section>`;
}

function recurringScreen(): string {
  return `
    ${messageHtml()}
    <section class="card">
      <h1>Ricorrenze</h1>
      <p class="muted">Rilevate in locale. Ogni voce attesa viene confermata o corretta dall'import successivo.</p>
      ${
        recurringItems.length === 0
          ? `<p class="empty">Nessuna ricorrenza.</p>`
          : `<ul class="list">${recurringItems
              .map(
                (item) => `
          <li>
            <span class="grow"><strong>${esc(item.label)}</strong><span class="meta">${esc(item.cadence)} · prossima ${esc(
              day(item.next_date),
            )}</span></span>
            <button class="ghost" data-act="rec-add" data-id="${esc(item.id)}">Attesa</button>
          </li>`,
              )
              .join("")}</ul>`
      }
    </section>`;
}

function favoritesScreen(): string {
  return `
    ${messageHtml()}
    <section class="card">
      <h1>Preferiti</h1>
      <p class="muted">Spese tipo a un tocco. Richiamabili dal widget e dalla voce.</p>
      ${
        favorites.length === 0
          ? `<p class="empty">Nessun preferito.</p>`
          : favorites
              .map(
                (favorite) => `
        <article class="event">
          <div class="event-main">
            <strong>${esc(favorite.label)}</strong>
            <span class="meta">${esc(money(favorite.amount_minor, favorite.currency))}${
              favorite.merchant ? ` · ${esc(favorite.merchant)}` : ""
            }</span>
          </div>
          <div class="inline">
            <button class="ghost" data-act="fav-add" data-id="${esc(favorite.id)}">Usa</button>
            <button class="icon" data-act="fav-del" data-id="${esc(favorite.id)}" aria-label="Elimina">✕</button>
          </div>
        </article>`,
              )
              .join("")
      }
    </section>`;
}

function parsedCard(source: string, viaVoice: boolean): string {
  if (!parsed) return "";
  const account = accounts.find((entry) => entry.name === parsed?.account_hint)?.id ?? null;
  return `
    <section class="card">
      <div class="title-row">
        <h2>${viaVoice ? "Voce interpretata" : "Testo interpretato"}</h2>
        <span class="badge">${parsed.income ? "entrata" : "uscita"}</span>
      </div>
      <p class="quote">“${esc(parsed.raw)}”</p>
      <form data-form="parsed">
        <input type="hidden" name="source" value="${esc(source)}" />
        <input type="hidden" name="occurred_at" value="${esc(parsed.occurred_at)}" />
        <input type="hidden" name="category" value="${esc(parsed.category_hint ?? "")}" />
        <div class="row">
          <label>Importo
            <input name="amount" inputmode="decimal" value="${esc(
              (Math.abs(parsed.amount_minor) / 100).toFixed(2).replace(".", ","),
            )}" required />
          </label>
          <label>Valuta
            <select name="currency">${["EUR", "USD", "CHF", "GBP"]
              .map((code) => `<option ${parsed?.currency === code ? "selected" : ""}>${code}</option>`)
              .join("")}</select>
          </label>
        </div>
        <label>Esercente
          <input name="merchant" value="${esc(parsed.merchant ?? "")}" maxlength="120" />
        </label>
        <label>Conto
          <select name="account">${accountOptions(account)}</select>
        </label>
        <label class="check">
          <input type="checkbox" name="income" ${parsed.income ? "checked" : ""} />
          <span>Entrata</span>
        </label>
        <button type="submit">Metti in coda</button>
      </form>
      <p class="meta">Data: ${esc(day(parsed.occurred_at))} · categoria probabile: ${esc(
        parsed.category_hint ?? "nessuna",
      )}</p>
    </section>`;
}

function textScreen(): string {
  return `
    ${messageHtml()}
    <section class="card">
      <h1>Testo e incolla</h1>
      <p class="muted">Scrivi una frase o incolla il testo di una notifica bancaria. La grammatica è locale.</p>
      <form data-form="text">
        <label>Frase
          <textarea name="text" rows="3" placeholder="12 euro bar Visa ieri" required>${esc(
            parsed?.raw ?? "",
          )}</textarea>
        </label>
        <div class="row">
          <button type="button" class="ghost" data-act="paste">Incolla</button>
          <button type="submit">Analizza</button>
        </div>
      </form>
      ${note("Nessun testo viene inviato fuori dal telefono. Il testo grezzo non viene salvato dopo la conferma.")}
    </section>
    ${parsedCard("text", false)}`;
}

function voiceScreen(): string {
  return `
    ${messageHtml()}
    <section class="card">
      <h1>Voce</h1>
      <p class="muted">Dettatura sul dispositivo. Se l'italiano offline non è disponibile, la funzione si disattiva e lo dice.</p>
      <button class="mic ${voicePhase === "listening" ? "on" : ""}" data-act="voice-record">
        ${voicePhase === "listening" ? "Ferma" : "Premi e parla"}
      </button>
      ${note(
        api.demoMode
          ? "Anteprima: la frase è di prova. Su iOS e Android la dettatura usa il riconoscitore on-device."
          : "Il riconoscitore on-device arriva con M3; il pulsante si attiva solo quando il canale è pronto.",
      )}
      ${
        voiceTranscript
          ? `<p class="quote">“${esc(voiceTranscript)}”</p>
             <button class="ghost wide" data-act="voice-parse">Interpreta la frase</button>`
          : ""
      }
    </section>
    ${parsedCard("voice", true)}`;
}

function receiptScreen(): string {
  return `
    ${messageHtml()}
    <section class="card">
      <h1>Scontrino</h1>
      <p class="muted">OCR sul dispositivo: importo, esercente e data. L'immagine non resta salvata dopo la conferma.</p>
      <button data-act="receipt-scan">Scatta o scegli la foto</button>
      ${note(
        api.demoMode
          ? "Anteprima: il testo OCR è finto; la fotocamera non è usata."
          : "OCR (Vision su iOS, modello incluso su Android) arriva con M5.",
      )}
      ${ocrText ? `<pre class="ocr">${esc(ocrText)}</pre>` : ""}
    </section>
    ${parsedCard("receipt", false)}`;
}

function shareScreen(): string {
  return `
    ${messageHtml()}
    <section class="card">
      <h1>Condivisione</h1>
      <p class="muted">Share Extension (iOS) e share target (Android) mandano testo, immagini e PDF nella coda cifrata.</p>
      ${note("Il contenuto si legge solo con il vault aperto. Le estensioni non hanno chiavi private.")}
      <form data-form="text">
        <label>Testo condiviso
          <textarea name="text" rows="3" placeholder="Pagamento 4,50 euro caffè contanti" required>${esc(
            parsed?.raw ?? "",
          )}</textarea>
        </label>
        <button type="submit">Analizza e metti in coda</button>
      </form>
    </section>
    ${parsedCard("share", false)}`;
}

function renderApp(): void {
  const body: Record<Screen, () => string> = {
    home: homeScreen,
    queue: queueScreen,
    import: importScreen,
    more: moreScreen,
    accounts: accountsScreen,
    recurring: recurringScreen,
    favorites: favoritesScreen,
    text: textScreen,
    voice: voiceScreen,
    receipt: receiptScreen,
    share: shareScreen,
  };
  const back: Record<Screen, Screen | null> = {
    home: null,
    queue: null,
    import: null,
    more: null,
    accounts: "more",
    recurring: "more",
    favorites: "home",
    text: "home",
    voice: "home",
    receipt: "home",
    share: "home",
  };
  app.innerHTML = `
    <div class="screen">
      ${header(back[screen])}
      ${body[screen]()}
    </div>
    ${navBar()}`;
}

function render(): void {
  if (recovery) {
    renderRecovery();
    return;
  }
  if (!status) {
    app.innerHTML = `<p class="loading">Apertura dell'archivio…</p>`;
    return;
  }
  if (!status.unlocked) {
    renderGate();
    return;
  }
  renderApp();
}

async function run(task: () => Promise<void>): Promise<void> {
  try {
    await task();
    render();
  } catch (cause) {
    message = { kind: "err", text: cause instanceof Error ? cause.message : String(cause) };
    render();
  }
}

function succeed(text: string): void {
  message = { kind: "ok", text };
}

async function refresh(): Promise<void> {
  try {
    status = await api.vaultStatus();
  } catch (cause) {
    message = { kind: "err", text: cause instanceof Error ? cause.message : String(cause) };
    return;
  }
  if (status.unlocked) {
    try {
      queue = await api.pendingEvents();
      accounts = await api.accounts();
      mappings = await api.mappings();
      favorites = await api.favorites();
      settings = await api.settings();
      log = await api.eventLog();
      recurringItems = await api.recurring();
    } catch {
      extrasUnavailable = true;
    }
  } else {
    queue = { events: [], issues: [] };
  }
}

function parseAmount(raw: string): number {
  let text = raw.trim();
  if (text.includes(",") && text.includes(".")) text = text.replace(/\./g, "");
  return Number(text.replace(",", "."));
}

function go(next: Screen): void {
  screen = next;
  message = null;
  if (next !== "text" && next !== "share" && next !== "voice" && next !== "receipt") {
    parsed = null;
    ocrText = "";
  }
  render();
}

/* ---------- azioni ---------- */

app.addEventListener("click", (event) => {
  const target = (event.target as HTMLElement).closest<HTMLElement>("[data-act]");
  if (!target) return;
  const act = target.dataset.act;
  if (!act) return;

  if (act === "nav") {
    const next = target.dataset.screen as Screen | undefined;
    if (next) go(next);
    return;
  }

  if (act === "lock") {
    clearArmed = false;
    void run(async () => {
      await api.lockVault();
      message = null;
      recovery = null;
      parsed = null;
      await refresh();
    });
    return;
  }

  if (act === "recovery-done") {
    recovery = null;
    screen = "home";
    render();
    return;
  }

  if (act === "ack") {
    const id = target.dataset.id ?? "";
    void run(async () => {
      await api.ackEvent(id);
      await refresh();
      succeed("Evento confermato e rimosso dalla coda.");
    });
    return;
  }

  if (act === "clear-queue") {
    if (!clearArmed) {
      clearArmed = true;
      render();
      return;
    }
    clearArmed = false;
    void run(async () => {
      await api.clearQueue();
      await refresh();
      succeed("Coda svuotata.");
    });
    return;
  }

  if (act === "fav-add") {
    const id = target.dataset.id ?? "";
    const favorite = favorites.find((entry) => entry.id === id);
    if (!favorite) return;
    void run(async () => {
      await api.enqueueEvent({
        amount_minor: favorite.amount_minor,
        currency: favorite.currency,
        merchant: favorite.merchant,
        source: "widget_favorite",
        final_now: false,
        account_id: favorite.account_id,
        category: favorite.category,
      });
      await refresh();
      succeed(`${favorite.label} messo in coda.`);
    });
    return;
  }

  if (act === "fav-del") {
    const id = target.dataset.id ?? "";
    void run(async () => {
      favorites = await api.removeFavorite(id);
      succeed("Preferito eliminato.");
    });
    return;
  }

  if (act === "paste") {
    void navigator.clipboard
      .readText()
      .then((text) => {
        const area = app.querySelector<HTMLTextAreaElement>('textarea[name="text"]');
        if (area && text) {
          area.value = text;
          succeed("Testo incollato.");
        } else {
          message = { kind: "err", text: "Appunti vuoti o non accessibili." };
        }
        render();
      })
      .catch(() => {
        message = { kind: "err", text: "Appunti non accessibili: incolla a mano." };
        render();
      });
    return;
  }

  if (act === "voice-record") {
    if (!api.demoMode) {
      message = { kind: "err", text: "Dettatura on-device non ancora disponibile (M3)." };
      render();
      return;
    }
    if (voicePhase === "listening") {
      voicePhase = "done";
      voiceTranscript = "12 euro bar Visa ieri";
      render();
      return;
    }
    voicePhase = "listening";
    voiceTranscript = "";
    parsed = null;
    render();
    return;
  }

  if (act === "voice-parse") {
    void run(async () => {
      parsed = await api.parseText(voiceTranscript);
      succeed("Frase interpretata. Controlla i campi prima di salvare.");
    });
    return;
  }

  if (act === "receipt-scan") {
    if (!api.demoMode) {
      message = { kind: "err", text: "OCR sul dispositivo non ancora disponibile (M5)." };
      render();
      return;
    }
    void run(async () => {
      ocrText = await api.scanReceipt();
      parsed = await api.parseText(ocrText.split("\n").join(" "));
      const firstLine = ocrText.split("\n")[0]?.trim();
      if (parsed && firstLine) parsed.merchant = firstLine;
      succeed("Testo letto. Controlla importo, esercente e data.");
    });
    return;
  }

  if (act === "import-sample") {
    void run(async () => {
      importRows = await api.importPreview();
      importSelection = new Set(importRows.filter((row) => !row.duplicate && !row.suspicious).map((row) => row.id));
      succeed(`Lette ${importRows.length} righe di esempio.`);
    });
    return;
  }

  if (act === "import-commit") {
    const ids = [...importSelection];
    void run(async () => {
      const count = await api.importCommit(ids);
      importRows = [];
      importSelection = new Set();
      await refresh();
      succeed(`${count} righe importate in coda.`);
    });
    return;
  }

  if (act === "rec-add") {
    const id = target.dataset.id ?? "";
    const item = recurringItems.find((entry) => entry.id === id);
    if (!item) return;
    void run(async () => {
      await api.enqueueEvent({
        amount_minor: item.amount_minor,
        currency: "EUR",
        merchant: item.label,
        source: "import",
        final_now: false,
        occurred_at: item.next_date,
      });
      await refresh();
      succeed(`${item.label}: attesa messa in coda.`);
    });
  }
});

app.addEventListener("change", (event) => {
  const target = event.target as HTMLInputElement;

  if (target.matches("[data-recovery-ack]")) {
    const button = app.querySelector<HTMLButtonElement>('[data-act="recovery-done"]');
    if (button) button.disabled = !target.checked;
    return;
  }

  const importBox = target.closest<HTMLInputElement>("[data-import]");
  if (importBox) {
    if (importBox.checked) importSelection.add(importBox.dataset.import ?? "");
    else importSelection.delete(importBox.dataset.import ?? "");
    render();
    return;
  }

  const setting = target.closest<HTMLInputElement>("[data-setting]");
  if (setting && settings) {
    const next: api.Settings = JSON.parse(JSON.stringify(settings));
    const key = setting.dataset.setting;
    if (key === "channel") {
      const channel = setting.dataset.channel as api.ChannelId;
      next.channels[channel] = setting.checked;
    } else if (key === "direct_save") {
      next.direct_save = setting.checked;
    }
    void run(async () => {
      settings = await api.saveSettings(next);
      succeed("Impostazioni salvate.");
    });
    return;
  }

  const source = target.closest<HTMLSelectElement>("[data-source]");
  if (source) {
    const sourceKey = source.dataset.source ?? "";
    const accountId = source.value === "" ? null : source.value;
    void run(async () => {
      mappings = await api.assignSource(sourceKey, accountId);
      succeed(`Sorgente ${sourceKey} aggiornata.`);
    });
    return;
  }

  const file = target.closest<HTMLInputElement>('input[type="file"]');
  if (file && file.files && file.files[0]) {
    const chosen = file.files[0];
    void run(async () => {
      const text = await chosen.text();
      importRows = await api.importPreview(text);
      importSelection = new Set(importRows.filter((row) => !row.duplicate && !row.suspicious).map((row) => row.id));
      succeed(`${chosen.name}: ${importRows.length} righe lette.`);
    });
  }
});

app.addEventListener("submit", (event) => {
  const form = event.target as HTMLFormElement;
  if (!(form instanceof HTMLFormElement)) return;
  event.preventDefault();
  const data = new FormData(form);
  const kind = form.dataset.form;

  if (kind === "create" || kind === "unlock") {
    const password = String(data.get("password") ?? "");
    if (kind === "create" && password !== String(data.get("confirm") ?? "")) {
      message = { kind: "err", text: "Le password non coincidono." };
      render();
      return;
    }
    void run(async () => {
      if (kind === "create") {
        recovery = await api.createVault(password);
        parsed = null;
        await refresh();
      } else {
        await api.unlockVault(password);
        message = null;
        await refresh();
      }
    });
    return;
  }

  if (kind === "capture") {
    const amount = parseAmount(String(data.get("amount") ?? ""));
    if (!Number.isFinite(amount) || amount <= 0) {
      message = { kind: "err", text: "Importo non valido: usa per esempio 12,34." };
      render();
      return;
    }
    const minor = Math.round(amount * 100);
    const movement = String(data.get("kind") ?? "expense");
    const merchant = String(data.get("merchant") ?? "").trim();
    const accountId = String(data.get("account") ?? "");
    const finalNow = data.get("final_now") === "on";
    const saveFavorite = data.get("save_favorite") === "on";
    const currency = String(data.get("currency") ?? "EUR");
    void run(async () => {
      await api.enqueueEvent({
        amount_minor: movement === "expense" ? -minor : minor,
        currency,
        merchant: merchant === "" ? null : merchant,
        source: "text",
        final_now: finalNow,
        account_id: accountId === "" ? null : accountId,
      });
      if (saveFavorite && merchant !== "") {
        favorites = await api.addFavorite({
          label: merchant,
          amount_minor: movement === "expense" ? -minor : minor,
          currency,
          merchant,
          account_id: accountId === "" ? null : accountId,
          category: null,
        });
      }
      await refresh();
      succeed(saveFavorite && merchant !== "" ? "Evento in coda e preferito salvato." : "Evento messo in coda.");
    });
    return;
  }

  if (kind === "account") {
    const name = String(data.get("name") ?? "").trim();
    if (name === "") {
      message = { kind: "err", text: "Nome conto mancante." };
      render();
      return;
    }
    void run(async () => {
      await api.addAccount(name, String(data.get("detail") ?? "").trim());
      accounts = await api.accounts();
      succeed("Conto aggiunto.");
    });
    return;
  }

  if (kind === "text") {
    const text = String(data.get("text") ?? "").trim();
    if (text === "") return;
    void run(async () => {
      parsed = await api.parseText(text);
      succeed("Frase interpretata. Controlla i campi prima di salvare.");
    });
    return;
  }

  if (kind === "parsed") {
    const amount = parseAmount(String(data.get("amount") ?? ""));
    if (!Number.isFinite(amount) || amount <= 0) {
      message = { kind: "err", text: "Importo non valido." };
      render();
      return;
    }
    const minor = Math.round(amount * 100);
    const income = data.get("income") === "on";
    const merchant = String(data.get("merchant") ?? "").trim();
    const accountId = String(data.get("account") ?? "");
    const source = String(data.get("source") ?? "text");
    const occurredAt = String(data.get("occurred_at") ?? "");
    const category = String(data.get("category") ?? "");
    void run(async () => {
      await api.enqueueEvent({
        amount_minor: income ? minor : -minor,
        currency: String(data.get("currency") ?? "EUR"),
        merchant: merchant === "" ? null : merchant,
        source,
        final_now: false,
        occurred_at: occurredAt === "" ? undefined : occurredAt,
        account_id: accountId === "" ? null : accountId,
        category: category === "" ? null : category,
      });
      parsed = null;
      ocrText = "";
      voiceTranscript = "";
      voicePhase = "idle";
      screen = "queue";
      await refresh();
      succeed("Evento messo in coda.");
    });
  }
});

void refresh().then(render);
