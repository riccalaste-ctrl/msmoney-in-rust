import type { BacktestDto, BacktestYearDto } from "../bindings.specta";

// Fixture: sei anni campione della serie vera 1990-2025. I valori sono gli
// stessi del dataset incorporato (S&P 500 e Treasury: Damodaran; MSCI World:
// tabella pubblica che cita i factsheet MSCI), non numeri inventati.
function year(
  value: number,
  portfolio: number,
  sp500: number,
  msci: number,
  index: number,
  drawdown: number,
): BacktestYearDto {
  return { year: value, portfolio, sp500, msci_world: msci, index, drawdown };
}

const ANNI: BacktestYearDto[] = [
  year(1990, -0.0592, -0.031, -0.1652, 94.08, 0),
  year(1995, 0.3171, 0.3743, 0.2132, 401.2, 0),
  year(2000, -0.0257, -0.091, -0.1292, 611.8, -0.0257),
  year(2008, -0.1389, -0.3655, -0.4033, 452.1, -0.1389),
  year(2022, -0.1796, -0.1804, -0.1773, 1_735.4, -0.1796),
  year(2025, 0.1385, 0.1778, 0.216, 2_112.12, 0),
];

export const PROVA_STORICA: BacktestDto = {
  as_of: "10/12/2026",
  equity_share_bp: 6_000,
  window_years: 30,
  first_year: 1990,
  last_year: 2025,
  years: ANNI,
  final_index: 2_112.12,
  portfolio_cagr: 0.0884,
  sp500_cagr: null,
  msci_cagr: null,
  best_year: 1995,
  best_year_return: 0.3171,
  worst_year: 2022,
  worst_year_return: -0.1796,
  max_drawdown: -0.1796,
  max_drawdown_year: 2022,
  worst_window: {
    start_year: 1993,
    end_year: 2022,
    portfolio_cagr: 0.0807,
    sp500_cagr: 0.0955,
    msci_cagr: 0.0807,
  },
  best_window: {
    start_year: 1991,
    end_year: 2020,
    portfolio_cagr: 0.0934,
    sp500_cagr: 0.106,
    msci_cagr: 0.085,
  },
  median_window_cagr: 0.0881,
  rule:
    "La pagina fa scorrere i rendimenti veri dal 1990 al 2025 su un portafoglio dichiarato: la quota azionaria indicata segue l'S&P 500, il resto segue il Treasury a 10 anni, ribilanciato ogni anno, senza costi né imposte. I risultati non sono una previsione: sono ciò che è già successo, nello stesso ordine, con i suoi anni brutti al posto giusto.",
  quote:
    "Serie incorporate nel programma, non un download: S&P 500 e Treasury 10 anni dal 1928 (Damodaran, NYU Stern), MSCI World dal 1990.",
  sources: [
    "Damodaran, Historical Returns on Stocks, Bonds and Bills: 1928-2025 (NYU Stern)",
    "MSCI World, gross total return in USD, 1990-2025: tabella pubblica di Wikipedia «MSCI World» (CC BY-SA 4.0) che cita i factsheet MSCI; verificata sui factsheet gross USD di MSCI (© MSCI, dati proprietari)",
  ],
  source_urls: [
    "https://pages.stern.nyu.edu/~adamodar/New_Home_Page/datafile/histretSP.html",
    "https://en.wikipedia.org/wiki/MSCI_World",
  ],
  missing: [
    "Il portafoglio è dichiarato e semplice: quota azionaria sull'S&P 500, il resto su Treasury a 10 anni, ribilanciato ogni anno, senza costi, imposte e inflazione. Non è il tuo portafoglio reale.",
    "I dati MSCI World sono di proprietà di MSCI Inc.: qui sono riprodotti come storia incorporata a scopo informativo, senza ridistribuzione della serie come servizio. La tabella di Wikipedia è CC BY-SA 4.0.",
  ],
};
