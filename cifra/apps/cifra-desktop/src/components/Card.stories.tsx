import type { Story } from "@ladle/react";

import { Card, Stat } from "./Card";

export default {
  title: "Componenti/Card",
};

export const Base: Story = () => (
  <div className="grid max-w-xl gap-4 p-8">
    <Card title="Budget" hint="Novembre 2026">
      <div className="grid grid-cols-2 gap-6">
        <Stat label="Speso" value="1.234,56 €" note="su 2.000,00 €" />
        <Stat label="Disponibile" value="765,44 €" tone="pos" />
      </div>
    </Card>
    <Card title="Movimenti" action={<span className="text-[12px] text-muted">12 righe</span>}>
      <p className="text-[13px] text-ink-2">Nessuna operazione da riconciliare.</p>
    </Card>
  </div>
);

export const ConAzione: Story = () => (
  <Card title="Patrimonio" hint="Aggiornato oggi" onOpen={() => undefined}>
    <Stat label="Totale" value="184.115,41 €" />
  </Card>
);
