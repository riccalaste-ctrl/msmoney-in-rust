import { beforeEach, describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { App, type ScreenId } from "./App";
import { demo } from "./lib/demo";
import { setLocale } from "./lib/i18n";

beforeEach(() => {
  setLocale("it");
});

function render(screen: ScreenId): string {
  return renderToStaticMarkup(
    <App
      initialUnlocked
      initialScreen={screen}
      initialTheme="light"
      initialDensity="comfortable"
      initialBundle={demo}
    />,
  );
}

function between(html: string, start: string, end: string): string {
  const from = html.indexOf(start);
  if (from < 0) return "";
  const to = html.indexOf(end, from);
  return to < 0 ? "" : html.slice(from, to);
}

function topNavigation(html: string): string {
  return between(html, 'aria-label="Divisioni principali"', "</nav>");
}

function sidebar(html: string): string {
  return between(html, "<aside", "</aside>");
}

describe("shell di navigazione", () => {
  test("la barra superiore contiene solo divisioni, non le sezioni interne", () => {
    const page = render("overview");
    const top = topNavigation(page);

    for (const division of ["Quotidiano", "Portafoglio", "Patrimonio", "Decisioni", "Sistema"]) {
      expect(top).toContain(division);
    }
    for (const leaf of ["Panoramica", "Posizioni", "Sintesi", "Rendiconti", "Impostazioni"]) {
      expect(top).not.toContain(`>${leaf}<`);
    }
  });

  test("Panoramica e Portafoglio mostrano sidebar diverse e senza voci del top", () => {
    const overview = sidebar(render("overview"));
    expect(overview).toContain("Panoramica");
    expect(overview).toContain("Registro");
    expect(overview).not.toContain("Portafoglio");
    expect(overview).not.toContain("Posizioni");

    const portfolioPage = render("portfolio");
    const top = topNavigation(portfolioPage);
    const portfolio = sidebar(portfolioPage);
    expect(top).toContain("Portafoglio");
    expect(top).not.toContain("Posizioni");
    expect(top).not.toContain("Allocazione");
    expect(portfolio).toContain("Posizioni");
    expect(portfolio).toContain("Allocazione");
    expect(portfolio).not.toContain("Panoramica");
    expect(portfolio).not.toContain("Registro");
  });

  test("Panoramica espone calendario, rendimento per strumento e previsione", () => {
    const page = render("overview");
    expect(page).toContain("Reddito passivo");
    expect(page).toContain("Prossimi 12 mesi");
    expect(page).toContain("Rendimento per strumento");
    expect(page).toContain("Yield on cost");
    expect(page).toContain("Affitto garage");
  });

  test("Patrimonio espone Sintesi e Voci patrimoniali senza duplicare il top", () => {
    const page = render("wealth");
    const top = topNavigation(page);
    const wealth = sidebar(page);

    expect(top).toContain("Patrimonio");
    expect(top).not.toContain("Sintesi");
    expect(top).not.toContain("Voci patrimoniali");
    expect(wealth).toContain("Sintesi");
    expect(wealth).toContain("Voci patrimoniali");
    expect(wealth).not.toContain("Portafoglio");
    expect(page).toContain("Patrimonio");
  });

  test("la barra compatta sotto lg conserva le sezioni interne della divisione attiva", () => {
    const page = render("overview");
    const compact = between(page, 'aria-label="Navigazione rapida · Quotidiano"', "</nav>");

    for (const leaf of ["Panoramica", "Importa", "Registro", "Fatturazione"]) {
      expect(compact).toContain(leaf);
    }
    expect(compact).not.toContain("Portafoglio");
    expect(compact).not.toContain("Posizioni");
  });

  test("Decisioni mostra le sue tre sezioni e non le divisioni del top", () => {
    const page = render("analysis");
    const top = topNavigation(page);
    const decisions = sidebar(page);

    expect(top).toContain("Decisioni");
    for (const leaf of ["Rendiconti", "Analisi", "Pianificazione"]) {
      expect(decisions).toContain(leaf);
    }
    for (const division of ["Quotidiano", "Portafoglio", "Patrimonio", "Sistema"]) {
      expect(decisions).not.toContain(division);
    }
  });

  test("Portafoglio espone performance realizzata e del periodo", () => {
    const page = render("portfolio");
    expect(page).toContain("Plusvalenza realizzata");
    expect(page).toContain("Rendimento del periodo");
    expect(page).toContain("Flussi netti");
    expect(page).toContain("Proventi del periodo");
    expect(page).toContain("Commissioni del periodo");
  });

  test("Portafoglio espone tutte le operazioni titoli con campi etichettati", () => {
    const page = render("portfolio");
    expect(page).toContain("Operazioni titoli");
    for (const label of [
      "Tipo di operazione",
      "Strumento",
      "Conto titoli",
      "Conto di liquidità",
      "Quantità",
      "Prezzo unitario",
      "Commissioni",
      "Data",
    ]) {
      expect(page).toContain(label);
    }
    for (const operation of ["Acquisto", "Vendita", "Permuta", "Dividendo", "Cedola", "Split", "Commissione", "Trasferimento"]) {
      expect(page).toContain(operation);
    }
  });

  test("Portafoglio espone prezzi manuali, import CSV e simboli", () => {
    const page = render("portfolio");
    expect(page).toContain("Prezzi e dati");
    expect(page).toContain("Salva prezzo");
    expect(page).toContain("Importa CSV");
    expect(page).toContain("Simboli nel portafoglio");
    expect(page).toContain("Cache offline");
  });

  test("Portafoglio espone il confronto benchmark e l'import", () => {
    const page = render("portfolio");
    expect(page).toContain("Confronto benchmark");
    expect(page).toContain("Importa indice");
    expect(page).toContain("Nessun indice importato");
    expect(page).toContain("Confronta il portafoglio con un indice importato");
  });

  test("Impostazioni espone la soglia degli insight", () => {
    const page = render("settings");
    expect(page).toContain("Soglie degli insight");
    expect(page).toContain("Soglia di concentrazione");
    expect(page).toContain("Salva soglia");
  });
});
