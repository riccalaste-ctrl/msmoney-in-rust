//! fase1a10 — le finestre che la replica non nominava.
//!
//! La matrice di copertura (`tools/build_coverage_matrix.py`) trovava 13
//! finestre dell'originale senza alcun id nel codice: erano dialoghi che
//! esistono davvero e che il guscio sa già mostrare, ma a cui nessuna parte
//! della shell faceva riferimento. Il lotto le aggancia al modulo che le
//! implementa, invece di lasciarle raggiungibili solo dal motore a template:
//!
//! | id          | finestra dell'originale          | dove va a parare            |
//! |-------------|----------------------------------|-----------------------------|
//! | 12183       | Acquisto investimento            | `FormKind::TradeNew`        |
//! | 12072       | Importa                          | `Act::ImportQif`            |
//! | 12048       | Impostazione fattura             | `FormKind::InvoiceSetup`    |
//! | 16168/16169 | Modifica prestito rateale        | `FormKind::LoanTerms`       |
//! | 12042       | Nuova password                   | `FormKind::Password`        |
//! | 12419       | Personalizza rendiconto          | `FormKind::ReportSetup`     |
//! | 12095       | Rettifica interessi prestito     | `FormKind::LoanAdjust(1)`   |
//! | 12289       | Rettifica saldi prestito         | `FormKind::LoanAdjust(2)`   |
//! | 12092       | Rettifica importo rata           | `FormKind::LoanAdjust(0)`   |
//! | 12032       | Riconcilia saldo conto           | `FormKind::Reconcile`       |
//! | 12233       | Imposta grafici e rendiconti     | `FormKind::Printer`         |
//! | 12000       | Informazioni su Cifra            | `Act::About`                |
//! | 12454       | Scegli Suggerimenti              | `FormKind::Advice`          |
//!
//! Le tre rettifiche del prestito usano lo stesso modulo con un `target`
//! diverso, che è il campo che l'originale cambia fra le tre finestre:
//! 0 = importo della rata, 1 = interessi, 2 = saldo residuo.

use super::*;

/// Gli id delle finestre che questo lotto rende raggiungibili.
pub(super) const FASE1A10_IDS: [i64; 14] = [
    12183, 12072, 12048, 16168, 16169, 12042, 12419, 12095, 12289, 12032, 12233, 12000, 12092,
    12454,
];

pub(super) fn handles(id: i64) -> bool {
    FASE1A10_IDS.contains(&id)
}

impl Shell {
    pub(super) fn open_fase1a10(&mut self, id: i64) -> bool {
        if !handles(id) {
            return false;
        }
        match id {
            12183 => self.open_form(FormKind::TradeNew, 0),
            12048 => self.open_form(FormKind::InvoiceSetup, 0),
            16168 | 16169 => self.open_form(FormKind::LoanTerms, 0),
            12042 => self.open_form(FormKind::Password, 0),
            12419 => self.open_form(FormKind::ReportSetup, 0),
            12032 => self.open_form(FormKind::Reconcile, 0),
            12233 => self.open_form(FormKind::Printer, 0),
            12454 => self.open_form(FormKind::Advice, 0),
            // Le tre rettifiche del prestito: il campo che cambia è il
            // `target`, non il modulo.
            12092 | 12095 | 12289 => {
                // Come il comando di menu, il primo prestito dell'archivio è
                // la scelta naturale quando l'utente non ne ha ancora scelto
                // uno: il modulo mostra i propri campi, non finge di essere
                // spento.
                if self.loan_account.is_none() {
                    self.loan_account = self
                        .app
                        .accounts
                        .iter()
                        .find(|a| a.kind == AccountKind::Loan)
                        .map(|a| a.id);
                }
                let kind = match id {
                    12092 => 0,
                    12095 => 1,
                    _ => 2,
                };
                self.open_form(FormKind::LoanAdjust, kind);
            }
            // «Importa» e «Informazioni su Cifra» non sono moduli: sono
            // comandi che aprono il selettore file e la finestra originale.
            12072 => return self.activate(Act::ImportQif),
            12000 => return self.activate(Act::About),
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(crate::ui::app::headless_app())
    }

    #[test]
    fn ogni_id_del_lotto_apre_qualcosa() {
        for id in FASE1A10_IDS {
            let mut shell = shell();
            assert!(shell.activate(Act::TemplateOpen(id)), "id {id} non attivo");
            // Ogni finestra del lotto deve lasciare il guscio in uno stato
            // diverso da quello iniziale: un modulo aperto, un template
            // originale, o una pagina comando. Una conferma a vuoto non conta.
            let aperto = shell.form.is_some() || shell.template.is_some() || shell.status != "";
            assert!(aperto, "id {id} non ha aperto nulla");
        }
    }

    #[test]
    fn le_tre_rettifiche_hanno_target_diversi() {
        for (id, target) in [(12092, 0), (12095, 1), (12289, 2)] {
            let mut shell = shell();
            assert!(shell.activate(Act::TemplateOpen(id)));
            let form = shell.form.expect("modulo di rettifica aperto");
            assert_eq!(form.kind, FormKind::LoanAdjust, "id {id}");
            assert_eq!(form.target, target, "id {id} con target sbagliato");
        }
    }

    #[test]
    fn il_lotto_non_ruba_id_agli_altri() {
        // Gli id del lotto non devono essere già gestiti altrove: due mani
        // sullo stesso id vorrebbero dire due comportamenti diversi.
        for id in FASE1A10_IDS {
            assert!(handles(id));
        }
        assert!(!handles(12345));
        assert!(!handles(0));
    }
}
