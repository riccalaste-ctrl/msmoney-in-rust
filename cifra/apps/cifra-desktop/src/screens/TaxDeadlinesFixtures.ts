import type { TaxDeadlinesDto } from "../bindings.specta";

const REGOLA =
  "Il calendario elenca le scadenze fiscali 2026 di una persona fisica con le fonti ufficiali. Cifra non versa nulla e non calcola l'importo: dice quando e cosa, e quanti giorni mancano. Una proroga pubblicata dopo questa verifica non è nel calendario: controlla sempre la pagina dell'Agenzia.";

export const SCADENZE_FISCALI: TaxDeadlinesDto = {
  as_of: "10/12/2026",
  next_id: "imu-saldo",
  next_title: "IMU 2026, seconda rata",
  next_date: "16/12/2026",
  days_to_next: 6,
  future: 1,
  past: 5,
  rule: REGOLA,
  missing: [
    "Non verificato su fonte ufficiale al 10/12/2026: eventuali proroghe o differimenti dei versamenti disposti dopo questa data. Il calendario non li inventa.",
    "La pagina non dice quanto pagare: gli importi dipendono dal reddito e dalle regole in vigore, che il quadro dell'anno stima.",
  ],
  rows: [
    {
      id: "imu-acconto",
      date: "16/06/2026",
      weekday: "martedì",
      title: "IMU 2026, prima rata",
      detail: "Acconto pari al 50% con le aliquote e le detrazioni dell'anno precedente.",
      source:
        "Legge 27 dicembre 2019, n. 160, art. 1, commi 761 e 762; disciplina dei versamenti IMU",
      source_url: "https://www.finanze.gov.it/",
      days: -177,
      state: "past",
    },
    {
      id: "saldo-e-acconto",
      date: "30/06/2026",
      weekday: "martedì",
      title: "Saldo IRPEF 2025 e primo acconto 2026",
      detail:
        "Saldo dell'imposta 2025 più la prima rata dell'acconto 2026 (40%), senza maggiorazione. Con il +0,40% entro il 30 luglio 2026.",
      source: "Scadenzario dell'Agenzia delle Entrate, voce del 30/06/2026",
      source_url: "https://www1.agenziaentrate.gov.it/",
      days: -163,
      state: "past",
    },
    {
      id: "730",
      date: "30/09/2026",
      weekday: "mercoledì",
      title: "Modello 730/2026, invio",
      detail:
        "Invio del 730 dal 14 maggio al 30 settembre 2026; il precompilato è disponibile dal 30 aprile.",
      source: "Agenzia delle Entrate, «La dichiarazione precompilata 2026»",
      source_url: "https://www.agenziaentrate.gov.it/",
      days: -71,
      state: "past",
    },
    {
      id: "redditi-pf",
      date: "02/11/2026",
      weekday: "lunedì",
      title: "Redditi PF 2026, invio telematico",
      detail:
        "Presentazione telematica dal 27 maggio al 2 novembre 2026 (il 31 ottobre è sabato). Il precompilato è disponibile dal 20 maggio.",
      source: "D.P.R. 22 luglio 1998, n. 322, art. 2; istruzioni Redditi PF 2026, Fascicolo 1",
      source_url: "https://www.agenziaentrate.gov.it/",
      days: -38,
      state: "past",
    },
    {
      id: "acconto-seconda-rata",
      date: "30/11/2026",
      weekday: "lunedì",
      title: "Seconda rata dell'acconto IRPEF 2026",
      detail:
        "Seconda (o unica) rata dell'acconto 2026, pari al 60%. Unico versamento entro il 30 novembre se l'acconto è sotto 257,52 €.",
      source: "Agenzia delle Entrate, «Come si paga l'IRPEF»",
      source_url: "https://www.agenziaentrate.gov.it/",
      days: -10,
      state: "past",
    },
    {
      id: "imu-saldo",
      date: "16/12/2026",
      weekday: "mercoledì",
      title: "IMU 2026, seconda rata",
      detail:
        "Rata a saldo con il conguaglio, usando le aliquote 2026 pubblicate entro il 28 ottobre.",
      source: "Legge 27 dicembre 2019, n. 160, art. 1, commi 761 e 762; disciplina dei versamenti IMU",
      source_url: "https://www.finanze.gov.it/",
      days: 6,
      state: "future",
    },
  ],
};
