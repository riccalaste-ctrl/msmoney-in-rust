/** Storie che compongono la matrice visuale M1-05. */
export const screenStories = [
  "schermate--accesso--base",
  "schermate--panoramica",
  "schermate--importazione",
  "schermate--registro",
  "schermate--fatturazione",
  "schermate--portafoglio",
  "schermate--patrimonio",
  "schermate--rendiconti",
  "schermate--analisi",
  "schermate--pianificazione",
  "schermate--impostazioni",
] as const;

/** Tutte le storie presenti in Ladle: il test di completezza fallisce se ne manca una. */
export const allStories = [
  ...screenStories,
  "componenti--card--base",
  "componenti--card--con-azione",
  "componenti--command-palette--aperta",
] as const;
