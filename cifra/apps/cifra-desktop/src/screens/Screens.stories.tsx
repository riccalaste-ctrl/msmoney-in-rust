import type { Story } from "@ladle/react";

import { App, type ScreenId, type Theme } from "../App";

export default {
  title: "Schermate",
};

function screenStory(screen: ScreenId): Story {
  return function ScreenStory() {
    const params = new URLSearchParams(window.location.search);
    const theme: Theme = params.get("theme") === "dark" ? "dark" : "light";
    const density = params.get("density") === "compact" ? "compact" : "comfortable";
    return (
      <App
        initialUnlocked
        initialScreen={screen}
        initialTheme={theme}
        initialDensity={density}
      />
    );
  };
}

export const Panoramica = screenStory("overview");
export const Importazione = screenStory("import");
export const Registro = screenStory("ledger");
export const Fatturazione = screenStory("billing");
export const Portafoglio = screenStory("portfolio");
export const Patrimonio = screenStory("wealth");
export const Rendiconti = screenStory("reports");
export const Analisi = screenStory("analysis");
export const Pianificazione = screenStory("planning");
export const Impostazioni = screenStory("settings");
