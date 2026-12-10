import type { TaxRulesDto } from "../bindings.specta";

const REGOLA =
  "Il catalogo elenca le regole fiscali che Cifra conosce, con la fonte ufficiale accanto a ogni numero. Cifra calcola solo dove la regola è verificata: altrove mostra la base e dichiara che l'imposta non è stimata. Questo elenco non è consulenza fiscale e non sostituisce il commercialista.";

const MANCANTI = [
  "Regole non verificate su fonte ufficiale al 10/12/2026: eventuali proroghe dei versamenti 2026, tetti specifici di singole voci di spesa (per esempio spese veterinarie), trattamento delle partecipazioni estere. Restano fuori dal catalogo invece di essere stimate.",
  "Il catalogo dice quali regole Cifra conosce; non dice quanto devi pagare: le imposte sono calcolate solo dove la regola è verificata.",
];

function row(
  area: string,
  areaLabel: string,
  year: number,
  title: string,
  detail: string,
  source: string,
  sourceDate: string,
) {
  return {
    area,
    area_label: areaLabel,
    year,
    title,
    detail,
    source,
    source_url: "https://www.agenziaentrate.gov.it/",
    source_date: sourceDate,
  };
}

export const REGOLE_IN_VIGORE: TaxRulesDto = {
  as_of: "10/12/2026",
  total: 10,
  years: [2025, 2026],
  rule: REGOLA,
  missing: MANCANTI,
  groups: [
    {
      area: "irpef",
      label: "IRPEF",
      rows: [
        row(
          "irpef",
          "IRPEF",
          2025,
          "Tre scaglioni IRPEF 2025",
          "23% fino a 28.000 €; 35% oltre 28.000 € e fino a 50.000 €; 43% oltre 50.000 €.",
          "Legge 30 dicembre 2024, n. 207 (Bilancio 2025), art. 1, commi 2 e ss.; circolare AE 4/E del 16/05/2025",
          "2026-01-13",
        ),
        row(
          "irpef",
          "IRPEF",
          2026,
          "Secondo scaglione al 33% per il 2026",
          "23% fino a 28.000 €; 33% oltre 28.000 € e fino a 50.000 €; 43% oltre 50.000 €. Oltre 50.000 €: 13.700 € più 43% sull'eccedenza.",
          "Legge 30 dicembre 2025, n. 199 (Bilancio 2026), art. 1, comma 3 (GU n. 301 del 30/12/2025)",
          "2025-12-30",
        ),
        row(
          "irpef",
          "IRPEF",
          2026,
          "Sterilizzazione sopra 200.000 €",
          "Per redditi complessivi oltre 200.000 € le detrazioni al 19% scendono di 440 € (spese sanitarie escluse), insieme ad altre detrazioni indicate dalla norma.",
          "Legge 30 dicembre 2025, n. 199, art. 1, commi 3 e 4",
          "2025-12-30",
        ),
      ],
    },
    {
      area: "capital_gains",
      label: "Plusvalenze",
      rows: [
        row(
          "capital_gains",
          "Plusvalenze",
          2026,
          "Imposta sostitutiva ordinaria 26%",
          "Si applica alle plusvalenze e agli altri redditi diversi di natura finanziaria (azioni, quote di OICR, obbligazioni non pubbliche, valute, derivati) realizzati dal 1° luglio 2014.",
          "D.L. 24 aprile 2014, n. 66, art. 3, conv. legge 23 giugno 2014, n. 89; istruzioni Redditi PF 2026, Quadro RT",
          "2026-05-27",
        ),
        row(
          "capital_gains",
          "Plusvalenze",
          2026,
          "Titoli pubblici: 12,5% effettivo",
          "Interessi, premi e proventi dei titoli pubblici italiani ed equiparati scontano il 12,5%; per i redditi diversi la base è forfetaria al 48,08% dell'ammontare realizzato (48,08% × 26% ≈ 12,5%).",
          "D.P.R. 601/1973, art. 31; D.Lgs. 461/1997, art. 5, comma 2; circolare AE 19/E del 27/06/2014",
          "2014-06-27",
        ),
      ],
    },
    {
      area: "deductions",
      label: "Detrazioni e deduzioni",
      rows: [
        row(
          "deductions",
          "Detrazioni e deduzioni",
          2026,
          "Spese sanitarie: 19% oltre 129,11 €",
          "Detrazione del 19% sulla parte che supera la franchigia di 129,11 €; nessun tetto massimo di spesa. Alcune spese per persone con disabilità sono detraibili senza franchigia.",
          "TUIR art. 15, comma 1, lett. c) e comma 2; scheda AE «Spese sanitarie»",
          "2026-06-24",
        ),
        row(
          "deductions",
          "Detrazioni e deduzioni",
          2026,
          "Interessi mutuo prima casa: 19% su 4.000 €",
          "Detrazione del 19% sugli interessi e oneri accessori fino a 4.000 € annui complessivi, per mutui stipulati dal 1° gennaio 1993.",
          "TUIR art. 15, comma 1, lett. b) e comma 2; scheda AE «Interessi passivi per mutui»; istruzioni 730/2026 rigo E7",
          "2026-06-24",
        ),
        row(
          "deductions",
          "Detrazioni e deduzioni",
          2026,
          "Premi assicurativi: 19% con tetti distinti",
          "530 € per rischio di morte o invalidità permanente non inferiore al 5%; 1.291,14 € (al netto dei 530 €) per non autosufficienza; 750 € per polizze a tutela di persone con disabilità grave.",
          "TUIR art. 15, comma 1, lett. f); scheda AE «Premi di assicurazione»",
          "2026-06-24",
        ),
        row(
          "deductions",
          "Detrazioni e deduzioni",
          2026,
          "Previdenza complementare: deduzione 5.164,57 €",
          "I contributi a forme pensionistiche complementari e ai PEPP sono oneri deducibili dal reddito complessivo entro 5.164,57 € annui, non una detrazione del 19%.",
          "TUIR art. 10, comma 1, lett. e-bis); D.Lgs. 252/2005, art. 8, comma 4; scheda AE «Contributi previdenziali e assistenziali»",
          "2026-06-24",
        ),
      ],
    },
    {
      area: "crypto",
      label: "Cripto-attività",
      rows: [
        row(
          "crypto",
          "Cripto-attività",
          2026,
          "Cripto-attività: 33% dal 2026",
          "Aliquota ordinaria sui redditi da cripto-attività al 33%; resta al 26% per i redditi da token di moneta elettronica denominati in euro (Reg. UE 2023/1114).",
          "Legge 30 dicembre 2025, n. 199, che modifica l'art. 1, comma 24, legge 207/2024 (GU n. 301 del 30/12/2025)",
          "2025-12-30",
        ),
      ],
    },
  ],
};
