import { useState } from "react";
import type { Story } from "@ladle/react";

import { App, type ScreenId, type Theme } from "../App";
import type { DemoBundle } from "../bindings.specta";
import { demo } from "../lib/demo";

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

/** Banco di prova per il requisito M1-06a: 100.000 righe nel Registro. */
function stressBundle(): DemoBundle {
  const base = demo.periods[0]?.ledger ?? [];
  if (base.length === 0) return demo;
  const ledger = Array.from({ length: 100_000 }, (_, index) => {
    const row = base[index % base.length]!;
    return {
      ...row,
      id: `stress-${index}`,
      posting_id: `stress-posting-${index}`,
      memo: `${row.memo} · ${index}`,
    };
  });
  return {
    ...demo,
    periods: demo.periods.map((period, index) =>
      index === 0 ? { ...period, ledger } : period,
    ),
  };
}

export const Registro100k: Story = function Registro100kStory() {
  const [bundle] = useState(stressBundle);
  const params = new URLSearchParams(window.location.search);
  const theme: Theme = params.get("theme") === "dark" ? "dark" : "light";
  const density = params.get("density") === "compact" ? "compact" : "comfortable";
  return (
    <App
      initialUnlocked
      initialScreen="ledger"
      initialTheme={theme}
      initialDensity={density}
      initialBundle={bundle}
    />
  );
};
