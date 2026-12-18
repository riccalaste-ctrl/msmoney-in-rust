import { describe, expect, test } from "bun:test";
import { pairingLink, parsePairingLink } from "../src/pairing";
import { qrMatrix, qrSvg } from "../src/qr";

describe("link QR di pairing", () => {
  test("contiene solo indirizzo locale e chiavi di sessione", () => {
    const key = "0123456789ABCDEF0123456789abcdef";
    const link = pairingLink({
      host: "192.168.1.24",
      port: 51820,
      code: "482913",
      key,
      ttl_seconds: 180,
    });
    expect(link.startsWith("cifra://pair?")).toBe(true);
    expect(parsePairingLink(link)).toEqual({
      host: "192.168.1.24",
      port: 51820,
      code: "482913",
      key: key.toLowerCase(),
      ttl: 180,
    });
    // Mai dati dell'archivio o password nel QR.
    expect(link.toLowerCase()).not.toContain("password");
    expect(link.toLowerCase()).not.toContain("bundle");
    expect(link.toLowerCase()).not.toContain("conto");
  });

  test("accetta anche il link senza chiave (codice a 6 cifre)", () => {
    const link = "cifra://pair?host=192.168.1.30&port=52111&code=042718&ttl=180";
    expect(parsePairingLink(link)).toEqual({
      host: "192.168.1.30",
      port: 52111,
      code: "042718",
      key: "",
      ttl: 180,
    });
  });

  test("legge il payload QR prodotto dal desktop con indirizzo, porta, codice e chiave", () => {
    const desktopQr =
      "cifra://pair?host=172.20.10.2&port=58902&code=975852&key=b2dd4a3e271baeb25315fa9ba372760d&ttl=180";
    expect(parsePairingLink(desktopQr)).toEqual({
      host: "172.20.10.2",
      port: 58902,
      code: "975852",
      key: "b2dd4a3e271baeb25315fa9ba372760d",
      ttl: 180,
    });
    // Un QR di un altro sito o un testo qualsiasi non viene scambiato per Cifra.
    expect(parsePairingLink("https://example.com/pair?host=1.2.3.4&port=1&code=000000")).toBeNull();
    expect(parsePairingLink("solo testo")).toBeNull();
  });

  test("rifiuta link non validi o incoerenti", () => {
    expect(parsePairingLink("")).toBeNull();
    expect(parsePairingLink("https://pair?host=1.2.3.4&port=1&code=000000")).toBeNull();
    expect(parsePairingLink("cifra://pair?host=&port=1&code=000000")).toBeNull();
    expect(parsePairingLink("cifra://pair?host=1.2.3.4&port=0&code=000000")).toBeNull();
    expect(parsePairingLink("cifra://pair?host=1.2.3.4&port=70000&code=000000")).toBeNull();
    expect(parsePairingLink("cifra://pair?host=1.2.3.4&port=9&code=12")).toBeNull();
    expect(
      parsePairingLink("cifra://pair?host=1.2.3.4&port=9&code=000000&key=non-valida"),
    ).toBeNull();
    expect(parsePairingLink("cifra://pair?host=1.2.3.4&port=9&code=000000&ttl=99999")).toBeNull();
    expect(parsePairingLink("cifra://pair?host=1.2.3.4;rm&port=9&code=000000")).toBeNull();
  });

  test("il QR del pairing si genera e sta in una versione leggibile", () => {
    const link = pairingLink({
      host: "192.168.1.24",
      port: 51820,
      code: "482913",
      key: "0123456789abcdef0123456789abcdef",
      ttl_seconds: 180,
    });
    const matrix = qrMatrix(link);
    expect(matrix.size).toBeGreaterThanOrEqual(21);
    expect(matrix.cells.length).toBe(matrix.size);
    expect(qrSvg(link)).toContain("<svg");
    expect(link.length).toBeLessThanOrEqual(150);
  });
});
