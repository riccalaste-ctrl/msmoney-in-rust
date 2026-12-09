import type { Story } from "@ladle/react";

import { FirstRun } from "./FirstRun";

export default {
  title: "Schermate",
};

const FOLDER = "C:\\Users\\utente\\AppData\\Local\\Cifra";
const start = async () => ({ recoveryKey: "", dataDir: FOLDER });
const finish = async () => undefined;

/** GLO-7: primo avvio, passo «cartella dati». */
export const PrimoAvvio: Story = () => (
  <FirstRun defaultFolder={FOLDER} onStart={start} onFinish={finish} />
);

/** GLO-7: passo della chiave di recupero, con la chiave già generata. */
export const PrimoAvvioChiave: Story = () => (
  <FirstRun
    defaultFolder={FOLDER}
    initialStep={2}
    initialRecoveryKey={"7QK2-9WZM-4H3T-R8PA-6NDC"}
    onStart={start}
    onFinish={finish}
  />
);
