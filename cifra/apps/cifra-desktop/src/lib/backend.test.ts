import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { BackendError, previewImport, undoImport } from "./backend";
import { ERROR_CODE_PHRASES, messageForPayload } from "./errors";
import { hasPhrase, setLocale } from "./i18n";

const realFetch = globalThis.fetch;

const importRequest = {
  account_id: "conto-demo",
  file_name: "estratto.csv",
  content: "data;descrizione;importo\n2026-01-02;Bar;10,00",
  mapping: null,
};

/** Sostituisce fetch: il percorso d'errore reale di `post()` resta quello vero. */
function mockServer(status: number, body: unknown) {
  globalThis.fetch = (async () =>
    new Response(JSON.stringify(body), {
      status,
      headers: { "content-type": "application/json" },
    })) as unknown as typeof fetch;
}

async function rejectWith(request: Promise<unknown>): Promise<Error> {
  const cause = await request.then(
    () => null,
    (error: unknown) => error,
  );
  if (!(cause instanceof Error)) throw new Error("il percorso d'errore non ha lanciato");
  return cause;
}

beforeEach(() => {
  setLocale("en");
});

afterEach(() => {
  globalThis.fetch = realFetch;
});

describe("errori del motore nel percorso reale del frontend", () => {
  test("codice noto: frase del catalogo, mai il testo del server", async () => {
    mockServer(422, {
      code: "invalid",
      error: "parametro non valido: il separatore deve essere un solo carattere",
    });
    const error = await rejectWith(previewImport(importRequest));
    expect(error).toBeInstanceOf(BackendError);
    expect(error.message).toBe("Check the data you entered.");
    expect(error.message).not.toContain("separatore");
  });

  test("codice sconosciuto: fallback localizzato, non il codice", async () => {
    mockServer(500, { code: "codice_futuro", error: "errore grezzo del motore" });
    const error = await rejectWith(previewImport(importRequest));
    expect(error.message).toBe("Operation failed.");
    expect(error.message).not.toContain("errore grezzo");
  });

  test("payload senza codice: fallback localizzato, non il testo del server", async () => {
    mockServer(500, { error: "stato corrotto" });
    const error = await rejectWith(previewImport(importRequest));
    expect(error.message).toBe("Operation failed.");
    expect(error.message).not.toContain("stato corrotto");
  });

  test("anche un'azione passa dalla stessa regola", async () => {
    mockServer(409, { code: "nothing_to_undo", error: "operazione non annullabile" });
    const error = await rejectWith(undoImport("batch-1"));
    expect(error.message).toBe("Nothing to undo.");
  });

  test("in italiano il codice noto resta italiano", async () => {
    setLocale("it");
    mockServer(422, { code: "conflict", error: "operazione non consentita: x" });
    const error = await rejectWith(previewImport(importRequest));
    expect(error.message).toBe("Operazione non consentita.");
  });

  test("il ponte desktop non lascia passare il testo grezzo", () => {
    expect(messageForPayload("Password non corretta")).toBe("Incorrect password");
    expect(messageForPayload("errore dinamico: dettaglio interno")).toBe("Operation failed.");
  });

  test("il dettaglio di rete noto conserva la causa MEF", () => {
    expect(
      messageForPayload(
        "rete non disponibile: Rete non disponibile: il CSV MEF non è raggiungibile. La scala non viene costruita con dati inventati; controlla la connessione e riprova",
      ),
    ).toBe(
      "Network unavailable: the MEF CSV cannot be reached. The ladder is not built with invented data; check your connection and try again",
    );
  });

  test("ogni codice mappato ha una voce nel catalogo", () => {
    expect(Object.entries(ERROR_CODE_PHRASES).filter(([, phrase]) => !hasPhrase(phrase))).toEqual(
      [],
    );
  });
});
