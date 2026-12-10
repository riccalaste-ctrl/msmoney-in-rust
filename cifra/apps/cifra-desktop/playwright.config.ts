import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
  // La matrice visiva apre 176 contesti browser: il limite per test evita che
  // un singolo caso blocchi l'intera suite, mentre quello globale lascia
  // spazio a un run completo su una macchina sola.
  timeout: 180_000,
  // Misurato: la matrice visiva da sola impiega ~15 minuti e la suite intera
  // ~30 minuti sulla macchina di sviluppo. Il limite globale deve lasciare
  // spazio a un run completo senza override da riga di comando.
  globalTimeout: 2_700_000,
  expect: { timeout: 15_000 },
  // Il benchmark 60 fps gira isolato con `bun run e2e:perf`.
  testIgnore: /ledger\.perf\.spec\.ts/,
  fullyParallel: true,
  reporter: "list",
  use: {
    baseURL: "http://127.0.0.1:61000",
    trace: "retain-on-failure",
  },
  projects: [
    {
      name: "a11y",
      // Le mutazioni del registro usano il dev server condiviso: la matrice
      // visiva parte solo dopo che hanno ripristinato l'archivio.
      testIgnore: [
        /ledger\.keyboard\.spec\.ts/,
        /ledger\.perf\.spec\.ts/,
        /import\.spec\.ts/,
        /rules\.spec\.ts/,
        /payees\.spec\.ts/,
        /categories\.spec\.ts/,
        /flows\.spec\.ts/,
        /income\.spec\.ts/,
        /expenses\.spec\.ts/,
        /budget\.spec\.ts/,
        /scadenze\.spec\.ts/,
        /confronti\.spec\.ts/,
        /risparmio\.spec\.ts/,
        /previsione-cassa\.spec\.ts/,
        /insight\.spec\.ts/,
        /envelopes\.spec\.ts/,
        /activity-documents\.spec\.ts/,
        /activity-counterparties\.spec\.ts/,
        /activity-open-items\.spec\.ts/,
        /archive-reports\.spec\.ts/,
        /overview\.spec\.ts/,
        /agenda\.spec\.ts/,
        /portfolio\.spec\.ts/,
        /security-card\.spec\.ts/,
        /operations\.spec\.ts/,
        /lots\.spec\.ts/,
        /performance\.spec\.ts/,
        /allocation\.spec\.ts/,
        /rischio\.spec\.ts/,
        /cassaforte\.spec\.ts/,
        /esporta-importa\.spec\.ts/,
        /cronologia\.spec\.ts/,
        /ricerca\.spec\.ts/,
        /costi\.spec\.ts/,
        /prova-storia\.spec\.ts/,
        /cambi\.spec\.ts/,
        /sicurezza\.spec\.ts/,
        /aspetto\.spec\.ts/,
        /scorciatoie\.spec\.ts/,
        /informazioni\.spec\.ts/,
        /profilo\.spec\.ts/,
        /ribilanciamento\.spec\.ts/,
        /patrimonio\.spec\.ts/,
        /evoluzione\.spec\.ts/,
        /veicoli\.spec\.ts/,
        /previdenza\.spec\.ts/,
        /crediti\.spec\.ts/,
        /debiti\.spec\.ts/,
        /primo-avvio\.spec\.ts/,
        /shell\.visual\.spec\.ts/,
        // La matrice editoriale ha una propria configurazione e un proprio
        // suffisso di snapshot: qui girerebbe con riferimenti inesistenti.
        /editorial\.visual\.spec\.ts/,
      ],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      name: "mutations",
      testMatch: /ledger\.keyboard\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // L'import scrive sullo stesso archivio e2e: parte dopo le mutazioni
      // del registro e ripristina lo stato prima della matrice visiva.
      name: "imports",
      testMatch: /import\.spec\.ts/,
      dependencies: ["mutations"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le regole scrivono sullo stesso archivio e2e: partono dopo l'import e
      // ripristinano le regole seminate prima della matrice visiva.
      name: "rules",
      testMatch: /rules\.spec\.ts/,
      dependencies: ["mutations", "imports"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // I beneficiari si uniscono sullo stesso archivio e2e: dopo import e
      // regole, e ripristinano il proprio import prima della matrice visiva.
      name: "payees",
      testMatch: /payees\.spec\.ts/,
      dependencies: ["mutations", "imports", "rules"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Categorie: tag ed essenziale sullo stesso archivio e2e, dopo i
      // beneficiari; il test riporta tutto allo stato iniziale.
      name: "categories",
      testMatch: /categories\.spec\.ts/,
      dependencies: ["mutations", "imports", "rules", "payees"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // I flussi leggono soltanto: partono dopo le categorie, che rimettono
      // l'archivio com'era, e prima della matrice visiva.
      name: "flows",
      testMatch: /flows\.spec\.ts/,
      dependencies: ["mutations", "imports", "rules", "payees", "categories"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le entrate leggono soltanto: dopo i flussi, prima della matrice.
      name: "income",
      testMatch: /\/income\.spec\.ts/,
      dependencies: ["mutations", "imports", "rules", "payees", "categories", "flows"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il reddito degli investimenti legge soltanto: dopo le entrate.
      name: "investment-income",
      testMatch: /investment-income\.spec\.ts/,
      dependencies: ["mutations", "imports", "rules", "payees", "categories", "flows", "income"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le uscite leggono soltanto: dopo le entrate, prima della matrice.
      name: "expenses",
      testMatch: /expenses\.spec\.ts/,
      dependencies: ["mutations", "imports", "rules", "payees", "categories", "flows", "income"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il budget modifica un limite e lo ripristina: dopo le uscite.
      name: "budget",
      testMatch: /budget\.spec\.ts/,
      dependencies: [
        "mutations",
        "imports",
        "rules",
        "payees",
        "categories",
        "flows",
        "income",
        "expenses",
      ],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le scadenze aggiungono e cancellano una voce sullo stesso archivio:
      // dopo il budget, che ripristina i propri limiti.
      name: "schedule",
      testMatch: /scadenze\.spec\.ts/,
      dependencies: [
        "mutations",
        "imports",
        "rules",
        "payees",
        "categories",
        "flows",
        "income",
        "expenses",
        "budget",
      ],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // I confronti aggiungono e cancellano una scrittura sullo stesso archivio:
      // dopo le scadenze, che ripristinano il proprio calendario.
      name: "confronti",
      testMatch: /confronti\.spec\.ts/,
      dependencies: [
        "mutations",
        "imports",
        "rules",
        "payees",
        "categories",
        "flows",
        "income",
        "expenses",
        "budget",
        "schedule",
      ],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il risparmio aggiunge e cancella una scrittura sullo stesso archivio:
      // dopo i confronti, che ripristinano la propria scrittura.
      name: "savings",
      testMatch: /risparmio\.spec\.ts/,
      dependencies: [
        "mutations",
        "imports",
        "rules",
        "payees",
        "categories",
        "flows",
        "income",
        "expenses",
        "budget",
        "schedule",
        "confronti",
      ],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // La previsione di cassa aggiunge e cancella una scadenza sullo stesso
      // archivio: dopo il risparmio, che ripristina la propria scrittura.
      name: "cashflow",
      testMatch: /previsione-cassa\.spec\.ts/,
      dependencies: [
        "mutations",
        "imports",
        "rules",
        "payees",
        "categories",
        "flows",
        "income",
        "expenses",
        "budget",
        "schedule",
        "confronti",
        "savings",
      ],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Gli insight silenziano e ripristinano sullo stesso archivio: dopo la
      // cassa, che ripristina la propria scadenza.
      name: "insights",
      testMatch: /insight\.spec\.ts/,
      dependencies: [
        "mutations",
        "imports",
        "rules",
        "payees",
        "categories",
        "flows",
        "income",
        "expenses",
        "budget",
        "schedule",
        "confronti",
        "savings",
        "cashflow",
      ],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le buste creano, modificano e cancellano sullo stesso archivio: dopo
      // gli insight, che ripristinano le proprie silenziate.
      name: "envelopes",
      testMatch: /envelopes\.spec\.ts/,
      dependencies: [
        "mutations",
        "imports",
        "rules",
        "payees",
        "categories",
        "flows",
        "income",
        "expenses",
        "budget",
        "schedule",
        "confronti",
        "savings",
        "cashflow",
        "insights",
      ],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // L'agenda legge soltanto l'archivio: nessuna dipendenza dalle
      // mutazioni, può girare insieme alle altre letture.
      name: "agenda",
      testMatch: /agenda\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il registro del portafoglio legge soltanto: nessuna dipendenza dalle
      // mutazioni, può girare insieme alle altre letture.
      name: "portfolio",
      testMatch: /portfolio\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // La scheda strumento legge soltanto: nessuna dipendenza dalle mutazioni.
      name: "security-card",
      testMatch: /security-card\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le operazioni leggono soltanto: nessuna dipendenza dalle mutazioni.
      name: "operations",
      testMatch: /operations\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // I lotti leggono soltanto: nessuna dipendenza dalle mutazioni.
      name: "lots",
      testMatch: /lots\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // La performance legge soltanto: nessuna dipendenza dalle mutazioni.
      name: "performance",
      testMatch: /performance\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // L'allocazione legge soltanto: nessuna dipendenza dalle mutazioni.
      name: "allocation",
      testMatch: /allocation\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il rischio scrive una polizza sull'archivio e la cancella: parte dopo
      // le mutazioni che ripristinano lo stato e prima della matrice visiva.
      name: "risk",
      testMatch: /rischio\.spec\.ts/,
      dependencies: ["mutations", "imports", "rules", "payees", "categories"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // I costi leggono soltanto: nessuna dipendenza dalle mutazioni.
      name: "costs",
      testMatch: /costi\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // La cassaforte scrive sull'archivio del dev server: serve la sessione
      // sbloccata e i conti seminati dalle mutazioni.
      name: "vault",
      testMatch: /cassaforte\.spec\.ts/,
      dependencies: ["mutations"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Esporta e importa scrive sul server del primo archivio (registro delle
      // esportazioni) e sul secondo (importazione vera): serve la sessione e i
      // conti seminati dalle mutazioni del registro.
      name: "transfer",
      testMatch: /esporta-importa\.spec\.ts/,
      dependencies: ["mutations"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // La prova sulla storia legge soltanto il dataset incorporato: nessuna rete.
      name: "backtest",
      testMatch: /prova-storia\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // La rete e i provider: la pagina legge consensi, simboli e registro
      // dall'archivio dimostrativo, senza mai chiamare un provider.
      name: "network",
      testMatch: /rete-provider\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le valute leggono soltanto il dataset incorporato: nessuna rete.
      name: "currency",
      testMatch: /cambi\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Sicurezza cambia impostazioni dell'archivio e le rimette com'erano.
      name: "security",
      testMatch: /sicurezza\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Aspetto legge e scrive solo preferenze locali: nessun archivio.
      name: "appearance",
      testMatch: /aspetto\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le scorciatoie cambiano tema e densità: nessuna mutazione d'archivio.
      name: "shortcuts",
      testMatch: /scorciatoie\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Informazioni legge l'SBOM versionato: nessuna rete, nessun archivio.
      name: "about",
      testMatch: /informazioni\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // La pagina dei detraibili scrive i tag su un archivio suo, creato dai
      // test stessi: nessuna dipendenza dalle mutazioni del registro.
      name: "deductible",
      testMatch: /spese-detraibili\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le scadenze fiscali leggono soltanto il calendario: nessuna dipendenza.
      name: "tax-deadlines",
      testMatch: /scadenze-fiscali\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le regole in vigore leggono soltanto il catalogo: nessuna dipendenza.
      name: "tax-rules",
      testMatch: /regole-fiscali\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // La ricerca legge l'archivio seminato dalle mutazioni del registro.
      name: "search",
      testMatch: /ricerca\.spec\.ts/,
      dependencies: ["mutations"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // La cronologia legge il registro, che i test riempiono con modifiche
      // vere sul server del primo archivio: dopo le mutazioni del registro.
      name: "chronology",
      testMatch: /cronologia\.spec\.ts/,
      dependencies: ["mutations"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il profilo legge soltanto, tranne il salvataggio che aggiunge una
      // riga allo storico: nessun altro progetto legge lo storico del profilo.
      name: "profile",
      testMatch: /profilo\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il ribilanciamento legge soltanto, tranne il salvataggio dei target:
      // i test del file sono seriali e ripristinano i target 60/40.
      name: "rebalance",
      testMatch: /ribilanciamento\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il quadro dell'anno legge soltanto: nessuna dipendenza dalle mutazioni.
      name: "annual-tax",
      testMatch: /annual-tax\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il registro delle plusvalenze legge soltanto l'archivio.
      name: "sell-simulator",
      testMatch: /sell-simulator\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il prospetto della dichiarazione legge soltanto l'archivio.
      name: "declaration",
      testMatch: /declaration\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      name: "realized",
      testMatch: /realized\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Lo stato patrimoniale legge soltanto l'archivio.
      name: "patrimonio",
      testMatch: /patrimonio\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // L'evoluzione legge soltanto l'archivio.
      name: "evolution",
      testMatch: /evoluzione\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // I veicoli leggono soltanto l'archivio.
      name: "veicoli",
      testMatch: /veicoli\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // La previdenza legge soltanto l'archivio.
      name: "previdenza",
      testMatch: /previdenza\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // I crediti leggono soltanto l'archivio.
      name: "crediti",
      testMatch: /crediti\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il decumulo legge l'archivio e la configurazione FIRE salvata.
      name: "decumulo",
      testMatch: /decumulo\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il simulatore mutui legge l'archivio (debiti) e la configurazione FIRE salvata.
      name: "simulatore-mutui",
      testMatch: /mortgage-simulator\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // La linea della vita legge l'archivio (eventi, obiettivi) e la configurazione FIRE salvata.
      name: "lifeline",
      testMatch: /lifeline\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Gli scenari leggono l'archivio (eventi, scenari) e la configurazione FIRE salvata.
      name: "scenarios",
      testMatch: /scenarios\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il riepilogo attività legge soltanto l'archivio (categorie, fatture, scadenze).
      name: "activity-summary",
      testMatch: /activity-summary\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // I documenti leggono l'archivio e scrivono fatture (emissione e incasso):
      // un solo progetto, in serie, come le altre scritture. Dopo le
      // controparti: l'emissione di una fattura cambierebbe i totali emessi
      // che i test di lettura delle controparti asseriscono in assoluto.
      name: "activity-documents",
      testMatch: /activity-documents\.spec\.ts/,
      dependencies: ["activity-summary", "activity-counterparties"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le controparti leggono l'archivio e scrivono clienti (creazione):
      // un solo progetto, in serie, come le altre scritture. Dopo il
      // riepilogo, che legge soltanto: la creazione di un cliente non tocca
      // i totali del riepilogo, ma l'ordine rende la sequenza esplicita.
      name: "activity-counterparties",
      testMatch: /activity-counterparties\.spec\.ts/,
      dependencies: ["activity-summary"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Le partite aperte leggono l'archivio; il giro di incasso scrive in
      // ATT-2 (creazione e incasso di una fattura nuova): un solo progetto,
      // in serie, come le altre scritture. Ultimo della sequenza Attività:
      // la creazione di una fattura cambierebbe i totali emessi che i test
      // di lettura di Documenti e Controparti asseriscono in assoluto.
      name: "activity-open-items",
      testMatch: /activity-open-items\.spec\.ts/,
      dependencies: ["activity-summary", "activity-counterparties", "activity-documents"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // I report leggono l'archivio; il giro di modifica scrive movimenti
      // (aggiunta e cancellazione): un solo progetto, in serie, dopo le
      // letture Attività. La cancellazione ripristina i totali iniziali.
      name: "archive-reports",
      testMatch: /archive-reports\.spec\.ts/,
      dependencies: ["activity-summary", "activity-counterparties", "activity-documents", "activity-open-items"],
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // I debiti leggono soltanto l'archivio.
      name: "debiti",
      testMatch: /debiti\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il primo avvio lavora solo sulle storie dell'anteprima: nessun archivio.
      name: "first-run",
      testMatch: /primo-avvio\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Il quadro legge soltanto l'archivio: nessuna dipendenza dalle
      // mutazioni, può girare insieme alle altre letture.
      name: "overview",
      testMatch: /overview\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      // Nome storico del progetto: mantiene il suffisso degli snapshot
      // `-chromium-win32` già committati.
      name: "chromium",
      testMatch: /shell\.visual\.spec\.ts/,
      // Nessuna dipendenza: la matrice usa il proprio archivio (server 8788 e
      // Ladle 61002), quindi nessuna scrittura degli altri progetti la tocca.
      use: { ...devices["Desktop Chrome"], baseURL: "http://127.0.0.1:61002" },
    },
  ],
  webServer: [
    {
      command: "bun x ladle serve --port 61000",
      url: "http://127.0.0.1:61000",
      reuseExistingServer: true,
      timeout: 120_000,
    },
    {
      // Seconda preview per la sola matrice visiva: proxy verso il server
      // 8788, che ha un archivio mai toccato dai test che scrivono.
      command: "bun x ladle serve --port 61002",
      url: "http://127.0.0.1:61002",
      reuseExistingServer: false,
      timeout: 180_000,
      env: { CIFRA_API_TARGET: "http://127.0.0.1:8788" },
    },
    {
      // Il test M1-06 usa il vero motore Rust: niente mutazioni simulate.
      command: "bun scripts/e2e-dev-server.mjs",
      url: "http://127.0.0.1:8787/api/health",
      reuseExistingServer: false,
      timeout: 180_000,
    },
    {
      // Archivio pulito per il giro esporta → reimporta: nessun altro
      // progetto lo tocca, quindi il conteggio iniziale è zero.
      command: "bun scripts/e2e-dev-server.mjs",
      url: "http://127.0.0.1:8789/api/health",
      reuseExistingServer: false,
      timeout: 240_000,
      env: {
        CIFRA_DEV_DIR: "target/cifra-e2e-transfer",
        CIFRA_DEV_PORT: "8789",
        CIFRA_DEV_EMPTY: "1",
      },
    },
    {
      // Archivio dedicato alla matrice visiva: parte sempre pulito.
      command: "bun scripts/e2e-dev-server.mjs",
      url: "http://127.0.0.1:8788/api/health",
      reuseExistingServer: false,
      timeout: 240_000,
      env: { CIFRA_DEV_DIR: "target/cifra-e2e-visual", CIFRA_DEV_PORT: "8788" },
    },
  ],
});
