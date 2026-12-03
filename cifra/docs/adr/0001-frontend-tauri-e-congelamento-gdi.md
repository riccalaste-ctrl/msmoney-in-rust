# 0001 — Nuovo front-end Tauri v2; guscio Win32/GDI congelato
**Stato:** accettato
**Contesto:** il guscio GDI (~45.000 righe) esiste per la parità pixel con un software storico. Il nuovo prodotto vuole un'identità visiva originale (Bento, 2.5D, Sankey interattivo), accessibilità WCAG AA e distinzione netta da software di terzi. GDI non è adatto a nessuno di questi obiettivi.
**Decisione:** il nuovo front-end è Tauri v2 (TypeScript, React, Tailwind) sopra un core Rust condiviso. Il guscio GDI e quello egui restano **congelati** (solo correzioni critiche) finché il nuovo non ha parità funzionale, poi escono dalla build di prodotto.
**Alternative scartate:** riscrivere il guscio in egui (perde la parità senza guadagnare design); Electron/.NET (cambio di stack, più RAM); mantenere GDI (incompatibile con gli obiettivi di design e di distinzione legale).
**Conseguenze:** due front-end coesistono per un periodo; il confine è `cifra-api`. La "parità pixel" cessa di essere un requisito. Il prodotto nuovo non può dipendere dal codice del guscio.
