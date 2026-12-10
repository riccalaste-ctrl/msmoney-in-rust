import { beforeEach, describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";

import { Shortcuts } from "./Shortcuts";
import { DEFAULT_SHORTCUTS } from "../lib/shortcuts";
import { setLocale } from "../lib/i18n";

beforeEach(() => {
  setLocale("it");
});

describe("Scorciatoie (IMP-6)", () => {
  test("la tavola elenca le azioni vere con i tasti in uso", () => {
    const out = renderToStaticMarkup(
      <Shortcuts shortcuts={DEFAULT_SHORTCUTS} onShortcuts={() => {}} />,
    );
    for (const id of ["palette", "privacy", "theme", "density"]) {
      expect(out).toContain(`data-shortcut-row="${id}"`);
      expect(out).toContain(`data-shortcut-combo="${id}"`);
    }
    expect(out).toContain("Ctrl+K");
    expect(out).toContain("Ctrl+Shift+P");
    expect(out).toContain("Apri la palette dei comandi");
    expect(out).toContain("data-shortcut-filter=\"1\"");
    expect(out).toContain("data-shortcut-reset=\"1\"");
  });

  test("lo stato dice quante sono personalizzate", () => {
    const def = renderToStaticMarkup(
      <Shortcuts shortcuts={DEFAULT_SHORTCUTS} onShortcuts={() => {}} />,
    );
    expect(def).toContain('data-shortcut-status="1"');
    expect(def).toContain("4 scorciatoie attive, 0 personalizzate.");
    expect(def).toContain("Sono i tasti predefiniti.");

    const custom = renderToStaticMarkup(
      <Shortcuts
        shortcuts={{ ...DEFAULT_SHORTCUTS, theme: "Ctrl+Shift+Y" }}
        onShortcuts={() => {}}
      />,
    );
    expect(custom).toContain("1 personalizzate.");
    expect(custom).toContain("Ctrl+Shift+Y");
    expect(custom).toContain("Le modifiche valgono da subito");
  });

  test("ogni riga ha il comando per cambiare i tasti", () => {
    const out = renderToStaticMarkup(
      <Shortcuts shortcuts={DEFAULT_SHORTCUTS} onShortcuts={() => {}} />,
    );
    for (const id of ["palette", "privacy", "theme", "density"]) {
      expect(out).toContain(`data-shortcut-edit="${id}"`);
    }
    expect(out).toContain("Modifica");
  });
});
