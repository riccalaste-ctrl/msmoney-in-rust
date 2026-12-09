import { beforeEach, describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";

const store = new Map<string, string>();
Object.defineProperty(globalThis, "localStorage", {
  configurable: true,
  value: {
    getItem: (key: string) => store.get(key) ?? null,
    setItem: (key: string, value: string) => void store.set(key, value),
    removeItem: (key: string) => void store.delete(key),
    clear: () => store.clear(),
    key: (index: number) => [...store.keys()][index] ?? null,
    get length() {
      return store.size;
    },
  },
});

const i18n = await import("./i18n");

beforeEach(() => {
  i18n.setLocale("it");
  store.clear();
});

describe("catalogo delle traduzioni", () => {
  test("traduce le chiavi del catalogo in entrambe le lingue", () => {
    expect(i18n.translate("it", "overview.title")).toBe("Il quadro");
    expect(i18n.translate("en", "overview.title")).toBe("The picture");
    expect(i18n.translate("en", "ledger.statusReconciled")).toBe("Reconciled");
  });

  test("ripiega sull'italiano e poi sulla chiave", () => {
    expect(i18n.translate("en", "chiave.inesistente")).toBe("chiave.inesistente");
    expect(i18n.translate("it", "chiave.inesistente")).toBe("chiave.inesistente");
  });

  test("copre tutte le chiamate tr() con una frase inglese", () => {
    const files: string[] = [];
    const walk = (directory: string) => {
      for (const entry of readdirSync(directory, { withFileTypes: true })) {
        const path = join(directory, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (
          /\.(ts|tsx)$/.test(entry.name) &&
          !entry.name.endsWith(".test.ts") &&
          !entry.name.endsWith(".test.tsx") &&
          // Le storie Ladle sono fixture di sviluppo, non UI di prodotto.
          !entry.name.endsWith(".stories.tsx") &&
          // Le fixture condivise fra storie e test statici sono dati di
          // sviluppo, non UI di prodotto (le stringhe del motore restano
          // verbatim, come in Screens.stories.tsx).
          !entry.name.endsWith("Fixtures.ts")
        ) {
          files.push(path);
        }
      }
    };
    walk(join(import.meta.dir, ".."));
    const missing: string[] = [];
    for (const file of files) {
      const source = readFileSync(file, "utf8");
      for (const match of source.matchAll(/\btr\(\s*"((?:[^"\\]|\\.)*)"/g)) {
        const phrase = match[1].replace(/\\"/g, '"');
        if (!i18n.hasPhrase(phrase)) missing.push(`${phrase} (${file})`);
      }
    }
    expect(missing).toEqual([]);
    expect(i18n.phraseCount()).toBeGreaterThan(200);
  });

  test("non lascia testo utente hardcoded fuori dal catalogo", () => {
    // Restano fuori catalogo di proposito: brand, versione e scorciatoie; nomi di
    // eventi/tastiera, metodi HTTP, tag e campi di formato; codici valuta e algoritmi;
    // il comando tecnico mostrato quando mancano i dati demo; "Conto corrente", che è
    // il nome del conto demo usato come chiave di ricerca (dato utente, non traduzione).
    const allowed = new Set([
      "C",
      "Cifra",
      "Ctrl K",
      "Esc",
      "Cifra 0.1.0",
      "cargo run -p cifra-api --bin demo-export",
      "Enter",
      "Escape",
      "ArrowUp",
      "ArrowDown",
      "Tab",
      "Backspace",
      "POST",
      "GET",
      "INPUT",
      "TEXTAREA",
      "SELECT",
      "FITID",
      "UTC",
      "EUR",
      "USD",
      "GBP",
      "CHF",
      "XChaCha20-Poly1305",
      "Conto corrente",
    ]);
    const suspicious: string[] = [];
    // Attributi leggibili dall'utente: mai un literal, sempre catalogo o espressione.
    const attributeNames = new Set([
      "aria-label",
      "aria-description",
      "title",
      "placeholder",
      "alt",
      "label",
      "hint",
      "note",
    ]);
    // Una frase italiana in minuscolo ("nessun risultato", "caricamento in corso")
    // sarebbe scartata da un filtro che ignora i token in stile classe CSS. Qui
    // riconosciamo ogni literal multi-parola, maiuscolo o minuscolo, che non sia
    // davvero una lista di classi: copre anche le etichette dentro oggetti/array.
    const cssLike =
      /(^|\s)(flex|grid|btn|chip|panel|field|text-|bg-|border|rounded|px-|py-|mt-|mb-|ml-|mr-|w-|h-|gap-|items-|justify-|font-|leading-|tracking-|shadow|absolute|relative|sticky|hidden|overflow|transition|hover:|sm:|md:|lg:|xl:|tnum|label|sr-only|space-y|fade-in|hairline|max-w|min-w|place-items|backdrop|shrink|truncate|uppercase|col-|row-|self-|order-|basis-|grow|whitespace-|break-|list-|underline|tabular|cursor-|resize|appearance|inset-|z-|divide-|ring-|opacity-)/;
    const phraseLike =
      /^[A-Za-z\u00c0-\u017f]+(?:[\s,;:!?'\u2019]+[A-Za-z\u00c0-\u017f]+)+[.!?\u2026]?$/;
    const dialogNames = new Set(["confirm", "alert", "prompt"]);
    const files: string[] = [];
    const walk = (directory: string) => {
      for (const entry of readdirSync(directory, { withFileTypes: true })) {
        const path = join(directory, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (
          /\.(tsx|ts)$/.test(entry.name) &&
          !entry.name.endsWith(".test.ts") &&
          !entry.name.endsWith(".test.tsx") &&
          // Le storie Ladle sono fixture di sviluppo, non UI di prodotto.
          !entry.name.endsWith(".stories.tsx") &&
          // Le fixture condivise fra storie e test statici sono dati di
          // sviluppo, non UI di prodotto (le stringhe del motore restano
          // verbatim, come in Screens.stories.tsx).
          !entry.name.endsWith("Fixtures.ts")
        ) {
          files.push(path);
        }
      }
    };
    walk(join(import.meta.dir, ".."));
    for (const file of files) {
      const source = readFileSync(file, "utf8");
      const tree = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
      const visit = (node: ts.Node) => {
        if (ts.isJsxText(node)) {
          const text = node.getText(tree).trim();
          const visible =
            /[A-Za-z\u00c0-\u017f]{2,}/.test(text) &&
            !text.includes("XChaCha20") &&
            !/\bpx$/.test(text);
          if (visible && !allowed.has(text)) suspicious.push(`${text} (${file})`);
        }
        if (
          ts.isJsxAttribute(node) &&
          attributeNames.has(node.name.getText(tree)) &&
          node.initializer &&
          ts.isStringLiteral(node.initializer)
        ) {
          suspicious.push(`${node.initializer.text} (${file})`);
        }
        // confirm/alert/prompt: l'argomento visibile deve venire dal catalogo.
        if (ts.isCallExpression(node)) {
          const callee = node.expression;
          const name = ts.isIdentifier(callee)
            ? callee.text
            : ts.isPropertyAccessExpression(callee)
              ? callee.name.text
              : "";
          const argument = node.arguments[0];
          if (
            dialogNames.has(name) &&
            argument &&
            ts.isStringLiteral(argument) &&
            !allowed.has(argument.text) &&
            !i18n.hasPhrase(argument.text)
          ) {
            suspicious.push(`${argument.text} (${file})`);
          }
        }
        // document.title deve passare da translate()/tr() o da una chiave del catalogo.
        if (
          ts.isBinaryExpression(node) &&
          node.operatorToken.kind === ts.SyntaxKind.EqualsToken &&
          node.left.getText(tree) === "document.title" &&
          !/\b(translate|tr)\(|\bit\./.test(node.right.getText(tree))
        ) {
          suspicious.push(`document.title (${file})`);
        }
        // Frasi italiane in minuscolo, multi-parola e fuori catalogo. i18n.ts è il
        // catalogo stesso: le sue stringhe sono le traduzioni per definizione.
        if (ts.isStringLiteral(node) && !file.endsWith("i18n.ts")) {
          const text = node.text;
          if (
            !allowed.has(text) &&
            !i18n.hasPhrase(text) &&
            phraseLike.test(text) &&
            !cssLike.test(text)
          ) {
            suspicious.push(`${text} (${file})`);
          }
        }
        ts.forEachChild(node, visit);
      };
      visit(tree);
    }
    expect(suspicious).toEqual([]);
    // Il <title> statico di index.html può contenere solo il brand: la tagline
    // localizzata la imposta i18n.ts all'avvio.
    const indexHtml = readFileSync(join(import.meta.dir, "../..", "index.html"), "utf8");
    const staticTitle = /<title>([^<]*)<\/title>/.exec(indexHtml)?.[1]?.trim() ?? "";
    const tagline = staticTitle.replace(/^Cifra\s*[\u2014-]\s*/, "").trim();
    const brandOnly = tagline === "" || tagline === "Cifra";
    expect(brandOnly || i18n.hasPhrase(tagline)).toBe(true);
  });

  test("copre con una traduzione i messaggi passati a Error", () => {
    const files: string[] = [];
    const walk = (directory: string) => {
      for (const entry of readdirSync(directory, { withFileTypes: true })) {
        const path = join(directory, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (/\.(ts|tsx)$/.test(entry.name) && !entry.name.endsWith(".test.ts") && !entry.name.endsWith(".test.tsx")) {
          files.push(path);
        }
      }
    };
    walk(join(import.meta.dir, ".."));
    const missing: string[] = [];
    for (const file of files) {
      const source = readFileSync(file, "utf8");
      for (const match of source.matchAll(/new\s+(?:Backend)?Error\(\s*"((?:[^"\\]|\\.)*)"/g)) {
        const message = match[1].replace(/\\"/g, '"');
        if (!i18n.hasPhrase(message)) missing.push(`${message} (${file})`);
      }
    }
    expect(missing).toEqual([]);
    // Timeout esplicito: il test attraversa l'intero `src` con il parser TS e
    // impiega 3,4–5,0 s, al limite del default di 5 s: oltre il limite fallisce
    // per timeout anche se è verde (flake visto in 1 run su 5). Nessun
    // comportamento cambiato, solo margine.
  }, 20000);
});

describe("tr", () => {
  test("traduce frasi e riempie i segnaposto", () => {
    i18n.setLocale("en");
    expect(i18n.tr("Attività")).toBe("Assets");
    expect(i18n.tr("tra {n} giorni", { n: 3 })).toBe("in 3 days");
    expect(i18n.tr("Rate pagate: {paid} / {total}", { paid: 2, total: 12 })).toBe(
      "Payments made: 2 / 12",
    );
    expect(i18n.tr("Controlla i dati inseriti.")).toBe("Check the data you entered.");
    expect(i18n.tr("Nessuna operazione da annullare.")).toBe("Nothing to undo.");
    expect(i18n.tr("Tabulazione")).toBe("Tab");
    expect(i18n.tr("Comando disponibile solo nell'app desktop")).toBe(
      "Command available only in the desktop app",
    );
  });

  test("lascia intatte le frasi senza traduzione e i segnaposto sconosciuti", () => {
    expect(i18n.tr("Frase non tradotta")).toBe("Frase non tradotta");
    expect(i18n.tr("Ciao {nome}", { n: 1 })).toBe("Ciao {nome}");
  });
});

describe("persistenza della lingua", () => {
  test("salva la scelta e la rilegge come preferenza", () => {
    i18n.setLocale("en");
    expect(i18n.getLocale()).toBe("en");
    expect(store.get("cifra.locale")).toBe("en");
    expect(i18n.readLocale()).toBe("en");
    i18n.setLocale("it");
    expect(i18n.getLocale()).toBe("it");
    expect(store.get("cifra.locale")).toBe("it");
  });

  test("ignora valori non supportati e ripiega sull'italiano", () => {
    store.set("cifra.locale", "fr");
    expect(i18n.readLocale()).toBe("it");
    expect(i18n.isLocale("fr")).toBe(false);
    expect(i18n.isLocale("en")).toBe(true);
  });

  test("espone le due lingue con i tag corretti", () => {
    expect(i18n.LOCALES.map((entry) => entry.id)).toEqual(["it", "en"]);
    expect(i18n.localeTag("it")).toBe("it-IT");
    expect(i18n.localeTag("en")).toBe("en-US");
  });
});