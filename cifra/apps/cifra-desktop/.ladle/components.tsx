import type { GlobalProvider } from "@ladle/react";

import "../src/styles/main.css";

export const Provider: GlobalProvider = ({ children, globalState }) => (
  <div
    data-theme={globalState.theme}
    data-density="comfortable"
    className="min-h-screen bg-base p-8 text-ink"
  >
    {children}
  </div>
);
