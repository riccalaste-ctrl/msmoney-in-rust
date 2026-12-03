import type { Story } from "@ladle/react";

import { CommandPalette, type Command } from "./CommandPalette";

const commands: Command[] = [
  { id: "nav-overview", label: "Panoramica", group: "Vai a", run: () => undefined },
  { id: "nav-ledger", label: "Registro", group: "Vai a", run: () => undefined },
  { id: "privacy", label: "Attiva la modalità privacy", group: "Azione", run: () => undefined },
];

export default {
  title: "Componenti/Command Palette",
};

export const Aperta: Story = () => (
  <div className="min-h-[420px] p-8">
    <CommandPalette open commands={commands} onClose={() => undefined} />
  </div>
);
