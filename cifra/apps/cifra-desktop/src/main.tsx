import "@fontsource-variable/instrument-sans";
import "@fontsource/newsreader/400.css";
import "@fontsource/newsreader/500.css";
import "./styles/main.css";
import "./styles/mobile.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { tr } from "./lib/i18n";
import { isMobileApp } from "./lib/platform";

// La piattaforma serve al CSS prima del primo disegno: sul telefono cambiano
// aree sicure, barra in basso e dimensioni dei comandi.
document.documentElement.dataset.platform = isMobileApp() ? "mobile" : "desktop";

const container = document.getElementById("root");
if (!container) {
  throw new Error(tr("Elemento #root non trovato"));
}
createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
