import type { Story } from "@ladle/react";

import { Unlock } from "./Unlock";

export default {
  title: "Schermate/Accesso",
};

export const Base: Story = () => (
  <Unlock
    onUnlock={async () => undefined}
    onRecover={async () => undefined}
    onDemo={() => undefined}
    vaultState={{ exists: true, encrypted: true }}
  />
);
