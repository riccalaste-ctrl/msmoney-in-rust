import { beforeEach, describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";

import { Security } from "./Security";
import { setLocale } from "../lib/i18n";
import type { SecurityStateDto } from "../bindings.specta";

beforeEach(() => {
  setLocale("it");
});

const STATO: SecurityStateDto = {
  auto_lock_minutes: 15,
  privacy_mode: true,
  password_min_length: 8,
  encrypted: true,
  last_unlock_at: "2026-12-03T09:41:00Z",
};

function render(state: SecurityStateDto = STATO, privacy = true) {
  return renderToStaticMarkup(
    <Security
      security={state}
      onSecurity={() => {}}
      privacy={privacy}
      onPrivacy={() => {}}
      onLock={() => {}}
    />,
  );
}

describe("Sicurezza (IMP-1)", () => {
  test("mostra lo stato che riporta il motore, non una copia in pagina", () => {
    const out = render();
    expect(out).toContain('data-security-ready="1"');
    expect(out).toContain('data-security-encrypted="1"');
    expect(out).toContain("Sigillato con XChaCha20-Poly1305");
    expect(out).toContain('data-security-min-length="8"');
    expect(out).toContain("8 caratteri");
    expect(out).toContain('data-security-autolock="15"');
    expect(out).toContain("15 minuti");
    expect(out).toContain('data-security-privacy="1"');
    expect(out).toContain("Attiva: gli importi sono offuscati");
  });

  test("l'ultimo sblocco è la data del motore, formattata come le altre date", () => {
    const out = render();
    expect(out).toContain('data-security-last-unlock="2026-12-03T09:41:00Z"');
    expect(out).toContain("Ultimo sblocco: 03/12/2026");
    // L'ora arriva dallo stesso istante, non da un testo fisso.
    expect(out).toMatch(/03\/12\/2026 · \d{2}:\d{2}/);
  });

  test("archivio in chiaro e nessuno sblocco: la pagina lo dice e disattiva password e chiave", () => {
    const out = render(
      {
        auto_lock_minutes: 5,
        privacy_mode: false,
        password_min_length: 8,
        encrypted: false,
        last_unlock_at: null,
      },
      false,
    );
    expect(out).toContain('data-security-encrypted="0"');
    expect(out).toContain("Archivio in chiaro, senza password");
    expect(out).toContain("Nessuno sblocco registrato");
    expect(out).toContain('data-security-privacy="0"');
    expect(out).toContain("Non disponibile con archivio in chiaro.");
    // I comandi che cambiano il portachiavi sono disattivati.
    expect(out).toMatch(
      /data-security-password-submit="1"[^>]*disabled|disabled[^>]*data-security-password-submit="1"/,
    );
    expect(out).toMatch(
      /data-security-recovery-submit="1"[^>]*disabled|disabled[^>]*data-security-recovery-submit="1"/,
    );
  });

  test("le scelte di blocco automatico sono quelle che il motore accetta", () => {
    const out = render();
    for (const minutes of [1, 5, 15, 30, 60]) {
      expect(out).toContain(`value="${minutes}"`);
    }
    expect(out).toContain('data-security-lock="1"');
    expect(out).toContain("Blocca ora");
  });
});
