import { beforeEach, describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { InsightDto } from "../bindings/InsightDto";
import { setLocale } from "../lib/i18n";
import { InsightList } from "./InsightList";

const subscription: InsightDto = {
  id: "sub:Immobiliare Verdi",
  kind: "subscription",
  title: "Addebito ricorrente: Immobiliare Verdi",
  detail: "12 addebiti tra 02/12/2025 e 02/11/2026, importo medio 950,00 €",
  because: "stessa controparte, importo entro ±5 %, almeno 3 occorrenze",
  amount: { minor: 95000, currency: "EUR", text: "950,00 €" },
};

const anomaly: InsightDto = {
  id: "anomaly:Casa",
  kind: "anomaly",
  title: "Spesa sopra la norma: Casa",
  detail: "1.396,12 € nel periodo contro una media di 1.000,00 €",
  because: "valore oltre media + 2 deviazioni standard degli ultimi 12 mesi",
  amount: { minor: 139612, currency: "EUR", text: "1.396,12 €" },
};

function html({
  insights = [subscription, anomaly],
  silenced = ["sub:Vecchia palestra"],
  privacy = false,
  error = null,
}: {
  insights?: InsightDto[];
  silenced?: string[];
  privacy?: boolean;
  error?: string | null;
} = {}) {
  return renderToStaticMarkup(
    <InsightList
      insights={insights}
      silenced={silenced}
      privacy={privacy}
      busy={false}
      error={error}
      emptyText="No insights."
      onSilence={() => {}}
      onRestore={() => {}}
    />,
  );
}

beforeEach(() => {
  setLocale("en");
});

describe("lista insight", () => {
  test("mostra titoli, motivazioni e azioni con nome accessibile", () => {
    const page = html();
    expect(page).toContain("Recurring charge: Immobiliare Verdi");
    expect(page).toContain("Spending above normal: Casa");
    expect(page).toContain("Silence");
    expect(page).toContain('aria-label="Silence: Recurring charge: Immobiliare Verdi"');
    expect(page).toContain("Why:");
    expect(page).toContain("12 charges between");
  });

  test("mostra il conteggio dei silenziati e il ripristino", () => {
    const page = html({ silenced: ["sub:Vecchia palestra", "anomaly:Salute"] });
    expect(page).toContain("2 observations silenced");
    expect(page).toContain("stay hidden until you restore them");
    expect(page).toContain("Restore");
  });

  test("con tutte le osservazioni silenziate spiega lo stato e offre il ripristino", () => {
    const page = html({ insights: [], silenced: ["sub:Vecchia palestra"] });
    expect(page).toContain("All observations are silenced.");
    expect(page).toContain("1 observation silenced");
    expect(page).toContain("Restore");
    expect(page).not.toContain("<ul");
  });

  test("in Privacy Mode maschera importi, dettagli e motivazioni", () => {
    const page = html({ privacy: true });
    expect(page).toContain("•••••");
    expect(page).toContain("Detail hidden by Privacy Mode.");
    expect(page).toContain("reason hidden by Privacy Mode.");
    expect(page).not.toContain("950,00 €");
  });

  test("mostra l'errore in un messaggio annunciato", () => {
    const page = html({ error: "Could not silence the observation." });
    expect(page).toContain('role="alert"');
    expect(page).toContain("Could not silence the observation.");
  });
});
